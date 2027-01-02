// crates/uninstaller-core/src/errors/codes.rs v0.1.0
//! 稳定错误码最小集（docs/ARCHITECTURE.md §15.6、docs/API-REFERENCE.md §6.2）。
//!
//! `raw` 为 Win32 `GetLastError` / `HRESULT` 原值（`0x8007xxxx` 形式由系统错误码
//! 加 `FACILITY_WIN32` 构成）；纯逻辑层无原始错误值时为 `0`。
//! 错误码是日志与详情区的检索键，**不作为界面主文案**（界面用 i18n 词条）。

use super::ErrorCode;

/// Config 域：`config.json` JSON 语法/类型错误。
pub const CONFIG_PARSE_FAILED: ErrorCode = ErrorCode::new("config.parse_failed", 0);
/// Config 域：`schema_version` 高于程序支持。
pub const CONFIG_SCHEMA_TOO_NEW: ErrorCode = ErrorCode::new("config.schema_too_new", 0);
/// Config 域：便携目录/数据根不可写（`ERROR_ACCESS_DENIED`）。
pub const CONFIG_WRITE_DENIED: ErrorCode = ErrorCode::new("config.write_denied", 0x8007_0005);
/// Config 域：语言值非法已回退 `zh-CN`。
pub const CONFIG_LANGUAGE_INVALID: ErrorCode = ErrorCode::new("config.language_invalid", 0);
/// Scan 域：注册表/目录访问被拒。
pub const SCAN_SOURCE_ACCESS_DENIED: ErrorCode =
    ErrorCode::new("scan.source_access_denied", 0x8007_0005);
/// Scan 域：来源降级（超时/解析失败）。
pub const SCAN_SOURCE_DEGRADED: ErrorCode = ErrorCode::new("scan.source_degraded", 0);
/// Scan 域：当前系统无 Appx 能力（Win7）。
pub const SCAN_STORE_UNSUPPORTED: ErrorCode = ErrorCode::new("scan.store_unsupported", 0x8007_0032);
/// Scan 域：目录不可读/不存在/超限，大小不可用。
pub const SCAN_SIZE_UNAVAILABLE: ErrorCode = ErrorCode::new("scan.size_unavailable", 0);
/// Scan 域：图标提取失败（回退默认图标）。
pub const SCAN_ICON_FAILED: ErrorCode = ErrorCode::new("scan.icon_failed", 0);
/// Scan 域：单条条目处理 panic 已隔离（该项记 Warn 并跳过）。
pub const SCAN_ITEM_ISOLATED: ErrorCode = ErrorCode::new("scan.item_isolated", 0);
/// Policy 域：命中白名单/黑名单/受保护发布者。
pub const POLICY_PROTECTED_HIT: ErrorCode = ErrorCode::new("policy.protected_hit", 0);
/// Policy 域：检测到 junction/symlink 穿越或词法逃逸。
pub const POLICY_PATH_TRAVERSAL: ErrorCode = ErrorCode::new("policy.path_traversal", 0);
/// Policy 域：`.reg` 备份失败，已中止该分支删除。
pub const POLICY_BACKUP_FAILED: ErrorCode = ErrorCode::new("policy.backup_failed", 0);
/// Policy 域：命中用户排除列表。
pub const POLICY_EXCLUDED_BY_USER: ErrorCode = ErrorCode::new("policy.excluded_by_user", 0);
/// 平台通用：访问被拒（0x80070005）。
pub const OP_ACCESS_DENIED: ErrorCode = ErrorCode::new("op.access_denied", 0x8007_0005);
/// 平台通用：文件被占用（0x80070020）。
pub const OP_SHARING_VIOLATION: ErrorCode = ErrorCode::new("op.sharing_violation", 0x8007_0020);
/// 平台通用：目标不存在（0x80070002）。
pub const OP_NOT_FOUND: ErrorCode = ErrorCode::new("op.not_found", 0x8007_0002);
/// 平台通用：目标已存在（0x800700B7）。
pub const OP_ALREADY_EXISTS: ErrorCode = ErrorCode::new("op.already_exists", 0x8007_00B7);
/// 平台通用：服务正在运行（0x80070426）。
pub const OP_SERVICE_RUNNING: ErrorCode = ErrorCode::new("op.service_running", 0x8007_0426);
/// 平台通用：用户取消管理员授权（0x800704C7）。
pub const OP_CANCELLED: ErrorCode = ErrorCode::new("op.cancelled", 0x8007_04C7);
/// 平台通用：当前系统不支持该功能（0x80070032）。
pub const OP_UNSUPPORTED_OS: ErrorCode = ErrorCode::new("op.unsupported_os", 0x8007_0032);

/// 全部稳定错误码（用于唯一性/格式单测与日志字典导出）。
pub const ALL: &[ErrorCode] = &[
    CONFIG_PARSE_FAILED,
    CONFIG_SCHEMA_TOO_NEW,
    CONFIG_WRITE_DENIED,
    CONFIG_LANGUAGE_INVALID,
    SCAN_SOURCE_ACCESS_DENIED,
    SCAN_SOURCE_DEGRADED,
    SCAN_STORE_UNSUPPORTED,
    SCAN_SIZE_UNAVAILABLE,
    SCAN_ICON_FAILED,
    SCAN_ITEM_ISOLATED,
    POLICY_PROTECTED_HIT,
    POLICY_PATH_TRAVERSAL,
    POLICY_BACKUP_FAILED,
    POLICY_EXCLUDED_BY_USER,
    OP_ACCESS_DENIED,
    OP_SHARING_VIOLATION,
    OP_NOT_FOUND,
    OP_ALREADY_EXISTS,
    OP_SERVICE_RUNNING,
    OP_CANCELLED,
    OP_UNSUPPORTED_OS,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_codes_have_unique_stable_strings_and_valid_shape() {
        let mut seen = std::collections::BTreeSet::new();
        for code in ALL {
            assert!(seen.insert(code.stable), "重复错误码: {}", code.stable);
            let parts: Vec<&str> = code.stable.split('.').collect();
            // 稳定码为 `<域>.<状态>`（如 `config.parse_failed`）；i18n 键再加 `error.` 前缀成三段
            assert_eq!(parts.len(), 2, "错误码须为 <域>.<状态>: {}", code.stable);
            assert!(parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c == '_')));
        }
    }

    #[test]
    fn i18n_key_is_prefixed_with_error_domain() {
        assert_eq!(
            POLICY_BACKUP_FAILED.i18n_key(),
            "error.policy.backup_failed"
        );
        assert_eq!(OP_ACCESS_DENIED.raw_hex(), "0x80070005");
    }
}
