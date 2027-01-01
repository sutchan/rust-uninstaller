# scripts/build-matrix.ps1 v0.1.0
# 执行 B1~B6 构建矩阵与产物 sha256/manifest 校验（docs/QA-PLAN.md §3.3）。
# 用法：powershell -NoProfile -File scripts/build-matrix.ps1 [-BuildId yymmddhhmm]
# 产物统一写入 dist/，日志写入 reports/，均已在 .gitignore 中忽略。
param([string]$BuildId = "")

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo
$dist = Join-Path $repo 'dist'
$reports = Join-Path $repo 'reports'
New-Item -ItemType Directory -Force -Path $dist, $reports | Out-Null
$log = Join-Path $reports 'build-matrix.log'
$summary = [System.Collections.Generic.List[string]]::new()

function Write-Log([string]$line) {
    $text = "$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') $line"
    Add-Content -LiteralPath $log -Value $text -Encoding utf8
    Write-Output $text
}

function Invoke-Step([string]$name, [string]$exe, [string[]]$cmdArgs) {
    $env:BUILD_ID = $script:BuildId
    Write-Log "[$name] $exe $($cmdArgs -join ' ')"
    # 原生命令的 stderr（如 cargo 进度与 vcvarsall 的 reg.exe 告警）不得触发 Stop 终止
    $prevPref = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $stdout = & $exe @cmdArgs 2>&1
    $ErrorActionPreference = $prevPref
    $code = $LASTEXITCODE
    foreach ($line in $stdout) { Write-Log "  $line" }
    Write-Log "[$name] EXIT=$code"
    $script:summary.Add("$name=$code")
    return $code
}

function Import-VcEnv([string]$arch) {
    $vs = 'E:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvarsall.bat'
    if (-not (Test-Path $vs)) {
        $vs = 'C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat'
    }
    if (-not (Test-Path $vs)) { throw "未找到 vcvarsall.bat，无法设置 MSVC 环境" }
    $dump = cmd /c "`"$vs`" $arch && set"
    if ($LASTEXITCODE -ne 0) { throw "vcvarsall.bat $arch 执行失败" }
    foreach ($line in $dump) {
        $idx = $line.IndexOf('=')
        if ($idx -gt 0 -and $line -notmatch '^[A-Z]:\\') {
            [Environment]::SetEnvironmentVariable($line.Substring(0, $idx), $line.Substring($idx + 1), 'Process')
        }
    }
    # vcvarsall 通过 reg.exe 探测 SDK；若探测被安全策略阻断，则显式补齐 Windows SDK 10 路径
    $sdkRoot = 'E:\Windows Kits\10'
    $sdkVer = (Get-ChildItem (Join-Path $sdkRoot 'Lib') -Directory | Sort-Object Name -Descending |
        Select-Object -First 1).Name
    $short = if ($arch -eq 'x86') { 'x86' } else { 'x64' }
    $inc = "$sdkRoot\Include\$sdkVer\ucrt;$sdkRoot\Include\$sdkVer\um;$sdkRoot\Include\$sdkVer\shared"
    $lib = "$sdkRoot\Lib\$sdkVer\ucrt\$short;$sdkRoot\Lib\$sdkVer\um\$short"
    $env:INCLUDE = "$env:INCLUDE;$inc"
    $env:LIB = "$env:LIB;$lib"
    $env:PATH = "$env:PATH;$sdkRoot\bin\$sdkVer\$short"
    Write-Log "[VCENV] $arch SDK=$sdkVer 已导入（INCLUDE/LIB/PATH）"
}

function Find-SdkTool([string]$name) {
    foreach ($root in @('E:\Windows Kits\10\bin', 'C:\Program Files (x86)\Windows Kits\10\bin', 'E:\Program Files (x86)\Windows Kits\10\bin')) {
        if (Test-Path $root) {
            $hit = Get-ChildItem -Path $root -Recurse -Filter $name -ErrorAction SilentlyContinue |
                Sort-Object FullName -Descending | Select-Object -First 1
            if ($hit) { return $hit.FullName }
        }
    }
    throw "未找到 Windows SDK 工具：$name"
}

function Assert-Manifest([string]$exe, [string]$expected, [string]$tag) {
    $mt = Find-SdkTool 'mt.exe'
    $out = Join-Path $repo '.tmp\manifest-check.xml'
    New-Item -ItemType Directory -Force -Path (Split-Path $out) | Out-Null
    & $mt "-inputresource:$exe;#1" "-out:$out" | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "[$tag] mt.exe 提取 manifest 失败" }
    $xml = Get-Content -LiteralPath $out -Raw -Encoding UTF8
    Remove-Item -LiteralPath $out -Force
    if ($xml -notmatch "level=`"$expected`"") { throw "[$tag] manifest 期望 level=$expected，未匹配" }
    Write-Log "[$tag] manifest OK: level=$expected"
}

function Save-Artifact([string]$src, [string]$dest, [string]$tag) {
    Copy-Item -LiteralPath $src -Destination $dest -Force
    $hash = (Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash.ToLowerInvariant()
    Set-Content -LiteralPath "$dest.sha256" -Value "$hash  $(Split-Path -Leaf $dest)" -Encoding ascii
    Write-Log "[$tag] $(Split-Path -Leaf $dest) sha256=$hash"
}

$version = (Get-Content -LiteralPath (Join-Path $repo 'VERSION') -Raw).Trim()
$toml = Get-Content -LiteralPath (Join-Path $repo 'Cargo.toml') -Raw
if ($toml -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'Cargo.toml 缺少 [workspace.package].version' }
$pkgVersion = $Matches[1]
if ($version -ne $pkgVersion) { throw "B6 失败：VERSION=$version != workspace.version=$pkgVersion" }
Write-Log "[B6] VERSION=$version == workspace.version=$pkgVersion"

$matrix = @(
    @{ Tag = 'B1'; Target = 'x86_64-pc-windows-msvc'; VcArch = 'x64'; Features = ''; Exe = 'rust-uninstaller.exe'; Suffix = 'x86_64-installed'; Level = 'requireAdministrator' }
    @{ Tag = 'B2'; Target = 'i686-pc-windows-msvc';    VcArch = 'x86'; Features = ''; Exe = 'rust-uninstaller.exe'; Suffix = 'i686-installed';    Level = 'requireAdministrator' }
    @{ Tag = 'B3'; Target = 'x86_64-pc-windows-msvc'; VcArch = 'x64'; Features = '--no-default-features --features manifest-portable'; Exe = 'rust-uninstaller-portable.exe'; Suffix = 'x86_64-portable'; Level = 'asInvoker' }
    @{ Tag = 'B4'; Target = 'i686-pc-windows-msvc';    VcArch = 'x86'; Features = '--no-default-features --features manifest-portable'; Exe = 'rust-uninstaller-portable.exe'; Suffix = 'i686-portable';    Level = 'asInvoker' }
)

$failed = $false
foreach ($job in $matrix) {
    Import-VcEnv $job.VcArch
    $buildArgs = @('build', '--release', '-p', 'uninstaller-app', '--target', $job.Target)
    if ($job.Features) { $buildArgs += ($job.Features -split ' ') }
    $code = Invoke-Step $job.Tag 'cargo' $buildArgs
    if ($code -ne 0) { $failed = $true; continue }
    $src = Join-Path $repo "target\$($job.Target)\release\$($job.Exe)"
    $dest = Join-Path $dist "rust-uninstaller-$version-$($job.Suffix).exe"
    Save-Artifact $src $dest $job.Tag
    Assert-Manifest $dest $job.Level $job.Tag
}

# B5：互斥 feature 必须导致构建失败
Import-VcEnv 'x64'
$b5 = Invoke-Step 'B5' 'cargo' @('build', '-p', 'uninstaller-app', '--features', 'manifest-installed,manifest-portable')
if ($b5 -eq 0) {
    $failed = $true
    Write-Log '[B5] 反向用例异常通过（应失败）'
} else {
    Write-Log '[B5] 互斥 feature 正确失败（预期）'
}

Write-Log "SUMMARY: $($summary -join ', ')"
if ($failed) { throw '构建矩阵存在失败项，详见 reports/build-matrix.log' }
Write-Log 'MATRIX_PASS=YES'
