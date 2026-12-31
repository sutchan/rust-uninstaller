// crates/uninstaller-core/src/errors/tests.rs v0.1.0
//! `CoreError` 与错误码表单测。

use super::codes;
use super::*;

#[test]
fn new_dispatches_variant_by_code_domain() {
    let e = CoreError::new(
        codes::CONFIG_LANGUAGE_INVALID,
        "load_config",
        "config.json",
        "hint.none",
        "bad language",
    );
    assert!(matches!(e, CoreError::ConfigError(_)));
    let e = CoreError::new(
        codes::SCAN_SOURCE_DEGRADED,
        "scan",
        "HKLM\\Uninstall",
        "hint.retry",
        "degraded",
    );
    assert!(matches!(e, CoreError::ScanError(_)));
    let e = CoreError::new(
        codes::POLICY_BACKUP_FAILED,
        "reg_backup",
        "HKCU\\Software\\X",
        "hint.retry",
        "backup failed",
    );
    assert!(matches!(e, CoreError::PolicyError(_)));
    let e = CoreError::new(
        codes::OP_ACCESS_DENIED,
        "delete_file",
        "C:\\Program Files\\X",
        "hint.run_as_admin",
        "denied",
    );
    assert!(matches!(e, CoreError::OpError(_)));
}

#[test]
fn accessors_expose_log_fields() {
    let err = CoreError::new(
        codes::OP_SHARING_VIOLATION,
        "delete_file",
        "C:\\X\\a.dll",
        "hint.close_and_retry",
        "in use",
    );
    assert_eq!(err.code().stable, "op.sharing_violation");
    assert_eq!(err.code().raw_hex(), "0x80070020");
    assert_eq!(err.op(), "delete_file");
    assert_eq!(err.target(), "C:\\X\\a.dll");
    assert_eq!(err.hint_key(), "hint.close_and_retry");
    // Display 输出包含稳定错误码与 target，便于日志检索
    let text = err.to_string();
    assert!(text.contains("op.sharing_violation"));
    assert!(text.contains("C:\\X\\a.dll"));
}

#[test]
fn every_code_maps_to_a_documented_variant() {
    for code in codes::ALL {
        let op = "noop";
        let err = CoreError::new(*code, op, "t", "hint.none", "m");
        let ok = matches!(
            err,
            CoreError::ConfigError(_)
                | CoreError::ScanError(_)
                | CoreError::PolicyError(_)
                | CoreError::OpError(_)
        );
        assert!(ok, "错误码 {} 未落到已知域", code.stable);
        // i18n 键规则：error.<域>.<对象>.<状态>
        assert!(code.i18n_key().starts_with("error."));
    }
}
