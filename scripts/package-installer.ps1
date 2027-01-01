# scripts/package-installer.ps1 v0.1.0
# 用 Inno Setup 6 编译单文件安装版 exe、打包便携版 zip、生成 sha256 并执行静默安装/卸载冒烟。
# 用法：powershell -NoProfile -File scripts/package-installer.ps1 [-SkipSmoke]
param([switch]$SkipSmoke)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo
$dist = Join-Path $repo 'dist'
$tmp = Join-Path $repo '.tmp'
$reports = Join-Path $repo 'reports'
New-Item -ItemType Directory -Force -Path $dist, $tmp, $reports | Out-Null
$log = Join-Path $reports 'package-installer.log'

function Write-Log([string]$line) {
    $text = "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $line"
    Add-Content -LiteralPath $log -Value $text -Encoding utf8
    Write-Output $text
}

function Write-Sha256([string]$file) {
    $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
    Set-Content -LiteralPath "$file.sha256" -Value "$hash  $(Split-Path -Leaf $file)" -Encoding ascii
    Write-Log "SHA256 $(Split-Path -Leaf $file)=$hash"
}

function Find-Iscc {
    foreach ($p in @('E:\Program Files (x86)\Inno Setup 6\ISCC.exe',
                     'C:\Program Files (x86)\Inno Setup 6\ISCC.exe')) {
        if (Test-Path $p) { return $p }
    }
    $cmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    throw '未找到 Inno Setup 6 编译器 ISCC.exe'
}

$version = (Get-Content -LiteralPath (Join-Path $repo 'VERSION') -Raw).Trim()
$iscc = Find-Iscc
Write-Log "VERSION=$version ISCC=$iscc"

$builds = @(
    @{ Arch = 'x64'; Source = "rust-uninstaller-$version-x86_64-installed.exe"; Setup = "rust-uninstaller-setup-$version-x64.exe"; Inno64 = 'yes' }
    @{ Arch = 'x86'; Source = "rust-uninstaller-$version-i686-installed.exe";    Setup = "rust-uninstaller-setup-$version-x86.exe"; Inno64 = 'no' }
)
foreach ($b in $builds) {
    $src = Join-Path $dist $b.Source
    if (-not (Test-Path $src)) { throw "缺少矩阵产物：$src（请先运行 build-matrix.ps1）" }
    $args = @("/O$dist", "/DAppVersion=$version", "/DSourceExe=$src",
              "/DSetupName=$($b.Setup -replace '\.exe$','')", "/DInstall64Bit=$($b.Inno64)",
              (Join-Path $repo 'installer\installer.iss'))
    Write-Log "[ISCC-$($b.Arch)] $args"
    $prevPref = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    & $iscc @args 2>&1 | ForEach-Object { Write-Log "  $_" }
    $ErrorActionPreference = $prevPref
    if ($LASTEXITCODE -ne 0) { throw "ISCC 编译 $($b.Arch) 失败，退出码 $LASTEXITCODE" }
    Write-Sha256 (Join-Path $dist $b.Setup)
}

$readme = @'
rust-uninstaller 便携版（asInvoker，零注册表 / 零系统写入）
1. 解压后直接运行 rust-uninstaller-portable.exe，请勿删除同级 portable.flag。
2. 配置、缓存、日志全部位于 exe 同级 data\ 目录，全部为相对路径，换盘符后偏好保留。
3. 本形态不安装服务、不注册右键扩展、不创建计划任务，需管理员权限的动作不可用。
参见 docs/USER-GUIDE.md §2.2。
'@
foreach ($arch in @('x86_64', 'i686')) {
    $src = Join-Path $dist "rust-uninstaller-$version-$arch-portable.exe"
    if (-not (Test-Path $src)) { throw "缺少便携版产物：$src" }
    $stage = Join-Path $tmp "portable-$arch"
    if (Test-Path $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    Copy-Item -LiteralPath $src -Destination (Join-Path $stage 'rust-uninstaller-portable.exe')
    Set-Content -LiteralPath (Join-Path $stage 'portable.flag') -Value '' -Encoding ascii
    Set-Content -LiteralPath (Join-Path $stage 'README.txt') -Value $readme -Encoding utf8
    $zip = Join-Path $dist "rust-uninstaller-portable-$version-$arch.zip"
    if (Test-Path $zip) { Remove-Item -LiteralPath $zip -Force }
    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $zip -CompressionLevel Optimal
    Write-Log "[ZIP-$arch] $(Split-Path -Leaf $zip)"
    Write-Sha256 $zip
}

if ($SkipSmoke) { Write-Log 'SKIP_SMOKE=YES'; exit 0 }

$smokeDir = Join-Path $tmp 'smoke-install'
if (Test-Path $smokeDir) { Remove-Item -LiteralPath $smokeDir -Recurse -Force }
$setup = Join-Path $dist "rust-uninstaller-setup-$version-x64.exe"
$installLog = Join-Path $tmp 'smoke-install.log'
$uninstallLog = Join-Path $tmp 'smoke-uninstall.log'
Write-Log "[SMOKE] 静默安装到 $smokeDir"
& $setup "/VERYSILENT", "/NORESTART", "/SUPPRESSMSGBOXES", "/SP-", "/DIR=$smokeDir", "/LOG=$installLog" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "静默安装失败，退出码 $LASTEXITCODE（日志 $installLog）" }
foreach ($f in @('rust-uninstaller.exe', 'RemoveService.cmd', 'LICENSE.txt')) {
    if (-not (Test-Path (Join-Path $smokeDir $f))) { throw "静默安装缺少文件：$f" }
}
$startMenu = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\rust-uninstaller\rust-uninstaller.lnk'
if (-not (Test-Path $startMenu)) { throw '开始菜单快捷方式未创建' }
$desktop = Join-Path ([Environment]::GetFolderPath('Desktop')) 'rust-uninstaller.lnk'
if (-not (Test-Path $desktop)) { throw '桌面快捷方式未创建' }
Write-Log '[SMOKE] 安装校验通过（文件 + 开始菜单/桌面快捷方式）'

$unins = Join-Path $smokeDir 'unins000.exe'
Write-Log "[SMOKE] 静默卸载 $unins"
& $unins '/VERYSILENT', '/NORESTART', '/SUPPRESSMSGBOXES', "/LOG=$uninstallLog" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "静默卸载失败，退出码 $LASTEXITCODE（日志 $uninstallLog）" }
foreach ($p in @($smokeDir, $startMenu, $desktop,
                 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\rust-uninstaller_is1')) {
    if (Test-Path $p) { throw "卸载残留未清理：$p" }
}
if (Get-ScheduledTask -TaskName 'PendingDeleteCleanup' -TaskPath '\rust-uninstaller\' -ErrorAction SilentlyContinue) {
    throw '卸载后计划任务 \rust-uninstaller\PendingDeleteCleanup 仍存在'
}
Write-Log '[SMOKE] 卸载校验通过（安装目录、快捷方式、卸载键、计划任务均已清理）'
