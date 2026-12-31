// crates/uninstaller-core/src/policy/protected_lists.rs v0.1.0
//! 内置保护表（docs/ARCHITECTURE.md §8.2；**不可由用户解除**，NFR-04）。
//!
//! 表以常量数组内置随版本发布；路径类前缀依赖运行期根目录（`%WINDIR%` 等由
//! `ProtectedRules` 注入），因此这里只放与根目录无关的相对片段与名称表。

/// 受保护发布者（已归一化：小写、折叠空白）。
pub const PROTECTED_PUBLISHERS: &[&str] = &[
    "microsoft corporation",
    "microsoft windows",
    "microsoft® windows®",
];

/// 受保护进程（映像名小写；永不终止）。
pub const PROTECTED_PROCESSES: &[&str] = &[
    "system",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "services.exe",
    "lsass.exe",
    "winlogon.exe",
    "msmpeng.exe",
    "systemsettings.exe",
];

/// 受保护服务（服务名小写；删除请求直接拒绝并记 Error 日志）。
pub const PROTECTED_SERVICES: &[&str] = &[
    "rpcss",
    "dcomlaunch",
    "gpsvc",
    "windefend",
    "schedule",
    "eventlog",
    "wuauserv",
    "trustedinstaller",
    "bfe",
    "dhcp",
    "dnscache",
];

/// `%WINDIR%` 下受保护子目录（含 `%WINDIR%` 本身，见 `ProtectedRules::is_protected_path`）。
pub const WINDIR_PROTECTED_SUBDIRS: &[&str] =
    &["system32", "syswow64", "winsxs", "installer", "fonts"];

/// `%PROGRAMDATA%` 下受保护子目录。
pub const PROGRAM_DATA_PROTECTED_SUBDIRS: &[&str] = &["microsoft"];

/// 系统盘根下受保护目录（相对系统盘根，小写）。
pub const SYSTEM_DRIVE_PROTECTED: &[&str] = &["$recycle.bin", "boot", "recovery", "users\\default"];

/// 受保护注册表分支（小写比较键）。
pub const PROTECTED_REGISTRY_PREFIXES: &[&str] = &[
    "hklm\\system",
    "hklm\\sam",
    "hklm\\security",
    "hklm\\bcd00000000",
    "hklm\\software\\microsoft\\windows nt\\currentversion",
];
