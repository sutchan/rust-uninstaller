; installer/installer.iss v0.1.0
; rust-uninstaller 单文件安装版脚本（T21 / D12 / D5 / Q-06）。
; 依据：docs/ARCHITECTURE.md §12、§15.4；docs/QA-PLAN.md §3.3/§3.4；docs/USER-GUIDE.md §2.1。
; 编译方式（由 scripts/package-installer.ps1 调用，VERSION 为唯一来源）：
;   ISCC.exe /DAppVersion=<VERSION> /DSourceExe=<安装版 exe> ^
;     /DSetupName=rust-uninstaller-setup-<VERSION>-x64 installer/installer.iss
; 关键约束：
;   - 被安装的 exe 自带 resources/app.manifest（requireAdministrator，D5）；
;   - 仅清理本安装器创建的文件、快捷方式、Shell 注册表键与计划任务，不触碰用户数据目录
;     （%APPDATA%/rust-uninstaller、%LOCALAPPDATA%/rust-uninstaller 由用户自行决定）；
;   - /VERYSILENT /NORESTART 静默安装；/VERYSILENT /NORESTART /UNINSTALL 静默卸载。

#ifndef AppVersion
  #error "请通过 /DAppVersion=<VERSION> 传入根 VERSION 文件中的版本号"
#endif
#ifndef SourceExe
  #define SourceExe "..\dist\rust-uninstaller.exe"
#endif
#ifndef SetupName
  #define SetupName "rust-uninstaller-setup-" + AppVersion + "-x64"
#endif
#ifndef Install64Bit
  #define Install64Bit "yes"
#endif

#define AppId "{{9C6D7E38-4B12-4A0F-9E63-5F7A2C1D8B04}}"
#define AppVersionNumeric AppVersion + ".0"

[Setup]
AppId={#AppId}
AppName=rust-uninstaller
AppVersion={#AppVersion}
AppVerName=rust-uninstaller {#AppVersion}
AppPublisher=rust-uninstaller contributors
AppComments=Windows 专业卸载与系统清理工具（安装版，requireAdministrator）
AppContact=https://github.com/rust-uninstaller/rust-uninstaller
DefaultDirName={autopf}\rust-uninstaller
DefaultGroupName=rust-uninstaller
DisableProgramGroupPage=yes
UninstallDisplayName=rust-uninstaller {#AppVersion}
UninstallDisplayIcon={app}\rust-uninstaller.exe
SetupIconFile=..\assets\app.ico
OutputDir=..\dist
OutputBaseFilename={#SetupName}
Compression=lzma2/ultra64
SolidCompression=yes
LZMAUseSeparateProcess=yes
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=
WizardStyle=modern
VersionInfoCompany=rust-uninstaller contributors
VersionInfoDescription=rust-uninstaller installer
VersionInfoProductName=rust-uninstaller
VersionInfoProductTextVersion={#AppVersion}
VersionInfoVersion={#AppVersionNumeric}
#if Install64Bit == "yes"
ArchitecturesInstallIn64BitMode=x64compatible
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Checked
Name: "contextmenu"; Description: "Register Explorer ""Install & Trace"" shell entry"; GroupDescription: "Optional integration:"

[Files]
; 主程序：由 build.rs 嵌入 assets/app.ico、VERSIONINFO 与 requireAdministrator manifest
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "rust-uninstaller.exe"; Flags: ignoreversion
Source: "RemoveService.cmd"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{group}\rust-uninstaller"; Filename: "{app}\rust-uninstaller.exe"; IconFilename: "{app}\rust-uninstaller.exe"
Name: "{autodesktop}\rust-uninstaller"; Filename: "{app}\rust-uninstaller.exe"; IconFilename: "{app}\rust-uninstaller.exe"; Tasks: desktopicon

; 可选项：仅注册本工具自己的 Shell 扩展键，uninsdeletekey 保证卸载时按自身键精确删除。
[Registry]
Root: HKCR; Subkey: "Directory\shell\rust-uninstaller.trace"; ValueType: string; ValueName: ""; ValueData: "Install & Trace"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCR; Subkey: "Directory\shell\rust-uninstaller.trace\command"; ValueType: string; ValueName: ""; ValueData: """{app}\rust-uninstaller.exe"" /install ""%1"""; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCR; Subkey: "Directory\Background\shell\rust-uninstaller.trace"; ValueType: string; ValueName: ""; ValueData: "Install & Trace"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCR; Subkey: "Directory\Background\shell\rust-uninstaller.trace\command"; ValueType: string; ValueName: ""; ValueData: """{app}\rust-uninstaller.exe"" /install ""%V"""; Tasks: contextmenu; Flags: uninsdeletekey

; 卸载前置：仅删除本工具创建的计划任务；不调用未实现的服务参数、不删用户数据。
[UninstallRun]
Filename: "{app}\RemoveService.cmd"; Flags: runhidden; RunOnceId: "RemovePendingDeleteTask"

; 兜底清理安装器自身写入的残留文件（不越界删除用户目录与第三方项）。
[UninstallDelete]
Type: files; Name: "{app}\RemoveService.cmd"
Type: files; Name: "{app}\LICENSE.txt"
