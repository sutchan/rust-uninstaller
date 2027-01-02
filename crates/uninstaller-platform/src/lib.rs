// crates/uninstaller-platform/src/lib.rs v0.1.0
//! `uninstaller-platform`：uninstaller-core 所定义 trait 的 Windows 实现
//! （docs/ARCHITECTURE.md §4.1、docs/API-REFERENCE.md §1.1/§3）。
//!
//! - **唯一允许调用 Win32 的 crate**（`windows` / `windows-core` / `winreg` / `rusqlite`）；
//! - 依赖方向：`uninstaller-platform → uninstaller-core`（实现其 trait）；
//! - T09：三视图卸载键、MSI、Store、图标、运行时能力探测与 `apps_cache` SQLite 端。

#![deny(clippy::undocumented_unsafe_blocks)]

#[cfg(windows)]
pub mod appx;
#[cfg(windows)]
pub mod capabilities;
#[cfg(all(windows, feature = "sqlite"))]
pub mod db;
#[cfg(windows)]
pub mod gl;
#[cfg(windows)]
pub mod icons;
#[cfg(windows)]
pub mod paths;
#[cfg(windows)]
pub mod registry;
#[cfg(windows)]
pub mod shell;
#[cfg(windows)]
pub mod win;
#[cfg(windows)]
mod windows_impl;

#[cfg(windows)]
pub use windows_impl::{SystemClock, WindowsProvider};

/// 错误码映射辅助：把 Win32 错误码（`GetLastError`/`HRESULT`）转为 core 的稳定错误码。
///
/// 映射口径见 docs/ARCHITECTURE.md §9.7 与 §15.6：`ACCESS_DENIED` → `op.access_denied`、
/// `SHARING_VIOLATION` → `op.sharing_violation`、`FILE_NOT_FOUND`/`PATH_NOT_FOUND` → `op.not_found`、
/// `ALREADY_EXISTS`/`FILE_EXISTS` → `op.already_exists`、`SERVICE_ALREADY_RUNNING` 类 →
/// `op.service_running`、`ERROR_CANCELLED` → `op.cancelled`、`ERROR_CALL_NOT_IMPLEMENTED` →
/// `op.unsupported_os`；其余归 `op.error`（保留原值）。
#[must_use]
pub fn map_win32_error(raw: u32) -> uninstaller_core::errors::ErrorCode {
    use uninstaller_core::errors::ErrorCode;
    match raw {
        5 => ErrorCode::OP_ACCESS_DENIED,
        32 => ErrorCode::OP_SHARING_VIOLATION,
        2 | 3 => ErrorCode::OP_NOT_FOUND,
        80 | 183 => ErrorCode::OP_ALREADY_EXISTS,
        1056 | 1058 => ErrorCode::OP_SERVICE_RUNNING,
        1223 => ErrorCode::OP_CANCELLED,
        120 => ErrorCode::OP_UNSUPPORTED_OS,
        other => ErrorCode::new("op.error", other),
    }
}

#[cfg(feature = "test-support")]
pub use uninstaller_core::provider::FakePlatformProvider;

#[cfg(all(test, windows))]
mod contract_tests;
#[cfg(test)]
mod tests;
