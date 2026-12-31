// crates/uninstaller-platform/src/lib.rs v0.1.0
//! `uninstaller-platform`：uninstaller-core 所定义 trait 的 Windows 实现
//! （docs/ARCHITECTURE.md §4.1、docs/API-REFERENCE.md §1.1/§3）。
//!
//! - **唯一允许调用 Win32 的 crate**（`windows` / `windows-core` / `windows-future` / `winreg`）；
//! - 依赖方向：`uninstaller-platform → uninstaller-core`（实现其 trait）；
//! - 本仓库 M1 首轮只落地最小可编译骨架（`WindowsProvider` 的时钟/路径/能力占位与
//!   错误映射约定）；数据源、执行端与 ETW 实现按 docs/TASKS.md 的 T09 及后续任务补齐。

#![deny(clippy::undocumented_unsafe_blocks)]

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
/// `op.unsupported_os`；其余归 `op.access_denied` 之外的通用 `op.error`（保留原值）。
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

#[cfg(test)]
mod tests {
    use super::map_win32_error;

    #[test]
    fn win32_error_codes_map_to_stable_codes() {
        assert_eq!(map_win32_error(5).stable, "op.access_denied");
        assert_eq!(map_win32_error(32).stable, "op.sharing_violation");
        assert_eq!(map_win32_error(2).stable, "op.not_found");
        assert_eq!(map_win32_error(183).stable, "op.already_exists");
        assert_eq!(map_win32_error(1056).stable, "op.service_running");
        assert_eq!(map_win32_error(1223).stable, "op.cancelled");
        assert_eq!(map_win32_error(120).stable, "op.unsupported_os");
        let other = map_win32_error(1234);
        assert_eq!(other.stable, "op.error");
        assert_eq!(other.raw, 1234);
    }
}
