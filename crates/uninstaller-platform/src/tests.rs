// crates/uninstaller-platform/src/tests.rs v0.1.0
//! platform 基础单测（错误码映射，不依赖 Win32 运行）。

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
