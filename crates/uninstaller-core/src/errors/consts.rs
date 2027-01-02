// crates/uninstaller-core/src/errors/consts.rs v0.1.0
//! `ErrorCode` 的关联常量（`ErrorCode::CONFIG_PARSE_FAILED` 等书写别名）。
//!
//! 值的唯一来源仍是 [`super::codes`] 的常量表；本文件只做关联常量转发，
//! 让调用方可以写 `ErrorCode::POLICY_PROTECTED_HIT` 而不必到处 `use errors::codes`。

use super::{codes, ErrorCode};

impl ErrorCode {
    /// `config.parse_failed`（`config.json` JSON 语法/类型错误）。
    pub const CONFIG_PARSE_FAILED: Self = codes::CONFIG_PARSE_FAILED;
    /// `config.schema_too_new`（`schema_version` 高于程序支持）。
    pub const CONFIG_SCHEMA_TOO_NEW: Self = codes::CONFIG_SCHEMA_TOO_NEW;
    /// `config.write_denied`（数据根不可写）。
    pub const CONFIG_WRITE_DENIED: Self = codes::CONFIG_WRITE_DENIED;
    /// `config.language_invalid`（语言值非法已回退 `zh-CN`）。
    pub const CONFIG_LANGUAGE_INVALID: Self = codes::CONFIG_LANGUAGE_INVALID;
    /// `scan.source_access_denied`（注册表/目录访问被拒）。
    pub const SCAN_SOURCE_ACCESS_DENIED: Self = codes::SCAN_SOURCE_ACCESS_DENIED;
    /// `scan.source_degraded`（来源降级）。
    pub const SCAN_SOURCE_DEGRADED: Self = codes::SCAN_SOURCE_DEGRADED;
    /// `scan.store_unsupported`（当前系统无 Appx 能力）。
    pub const SCAN_STORE_UNSUPPORTED: Self = codes::SCAN_STORE_UNSUPPORTED;
    /// `scan.size_unavailable`（大小不可用）。
    pub const SCAN_SIZE_UNAVAILABLE: Self = codes::SCAN_SIZE_UNAVAILABLE;
    /// `scan.icon_failed`（图标提取失败）。
    pub const SCAN_ICON_FAILED: Self = codes::SCAN_ICON_FAILED;
    /// `scan.item_isolated`（单条条目 panic 已隔离）。
    pub const SCAN_ITEM_ISOLATED: Self = codes::SCAN_ITEM_ISOLATED;
    /// `policy.protected_hit`（命中白名单/黑名单/用户排除）。
    pub const POLICY_PROTECTED_HIT: Self = codes::POLICY_PROTECTED_HIT;
    /// `policy.path_traversal`（穿越或词法逃逸）。
    pub const POLICY_PATH_TRAVERSAL: Self = codes::POLICY_PATH_TRAVERSAL;
    /// `policy.backup_failed`（`.reg` 备份失败）。
    pub const POLICY_BACKUP_FAILED: Self = codes::POLICY_BACKUP_FAILED;
    /// `policy.excluded_by_user`（命中用户排除列表）。
    pub const POLICY_EXCLUDED_BY_USER: Self = codes::POLICY_EXCLUDED_BY_USER;
    /// `op.access_denied`（访问被拒，0x80070005）。
    pub const OP_ACCESS_DENIED: Self = codes::OP_ACCESS_DENIED;
    /// `op.sharing_violation`（文件被占用，0x80070020）。
    pub const OP_SHARING_VIOLATION: Self = codes::OP_SHARING_VIOLATION;
    /// `op.not_found`（目标不存在，0x80070002）。
    pub const OP_NOT_FOUND: Self = codes::OP_NOT_FOUND;
    /// `op.already_exists`（目标已存在，0x800700B7）。
    pub const OP_ALREADY_EXISTS: Self = codes::OP_ALREADY_EXISTS;
    /// `op.service_running`（服务正在运行，0x80070426）。
    pub const OP_SERVICE_RUNNING: Self = codes::OP_SERVICE_RUNNING;
    /// `op.cancelled`（用户取消，0x800704C7）。
    pub const OP_CANCELLED: Self = codes::OP_CANCELLED;
    /// `op.unsupported_os`（系统不支持该功能，0x80070032）。
    pub const OP_UNSUPPORTED_OS: Self = codes::OP_UNSUPPORTED_OS;
}
