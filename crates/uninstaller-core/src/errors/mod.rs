// crates/uninstaller-core/src/errors/mod.rs v0.1.0
//! 统一错误层级（N-01：`CoreError` 是唯一错误枚举，不设 `PlatformError`）。
//!
//! 每个错误携带：稳定错误码 [`ErrorCode`]（稳定字符串 + 十六进制原值）、`op`（操作）、
//! `target`（受影响对象）、`hint_key`（建议动作的 i18n 键）与 `message`（人话说明）。
//! 界面只展示「操作 + 对象 + 人话说明 + 建议动作」，错误码仅用于日志与详情区检索
//! （docs/ARCHITECTURE.md §9.7、docs/IMPLEMENTATION-SPEC.md §8.3）。

pub mod codes;
mod consts;

use std::fmt;

/// 稳定错误码：稳定字符串（发布后不改）+ 十六进制原值。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ErrorCode {
    /// 稳定字符串，形如 `policy.backup_failed`。
    pub stable: &'static str,
    /// Win32 `GetLastError`/HRESULT 原值；纯逻辑错误为 `0`。
    pub raw: u32,
}

impl ErrorCode {
    /// 构造错误码（`const` 以便错误码表作为常量定义）。
    #[must_use]
    pub const fn new(stable: &'static str, raw: u32) -> Self {
        Self { stable, raw }
    }

    /// 原值的 `0x` 八位大写十六进制表示（日志/详情区展示用）。
    #[must_use]
    pub fn raw_hex(&self) -> String {
        format!("0x{:08X}", self.raw)
    }

    /// 对应 i18n 键（`error.<stable>`，与 `docs/ARCHITECTURE.md` §15.6 一致）。
    #[must_use]
    pub fn i18n_key(&self) -> String {
        format!("error.{}", self.stable)
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.stable)
    }
}

/// 错误负载：所有错误变体共享同一组结构化字段（日志字段 `op`/`target`/`code` 的直接来源）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorDetail {
    /// 稳定错误码。
    pub code: ErrorCode,
    /// 操作（日志字段 `op`，如 `"delete_file"`）。
    pub op: &'static str,
    /// 受影响对象（日志字段 `target`，路径/键/服务名等）。
    pub target: String,
    /// 建议动作的 i18n 键（如 `hint.switch_installed_build`）。
    pub hint_key: &'static str,
    /// 人话说明（i18n 渲染前的内部描述，不直接作为界面主文案）。
    pub message: String,
}

impl ErrorDetail {
    /// 构造错误负载。
    pub fn new(
        code: ErrorCode,
        op: &'static str,
        target: impl Into<String>,
        hint_key: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            op,
            target: target.into(),
            hint_key,
            message: message.into(),
        }
    }
}

impl fmt::Display for ErrorDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}] {}: {}",
            self.code.stable, self.op, self.target, self.message
        )
    }
}

impl std::error::Error for ErrorDetail {}

/// 错误层级：Config / Scan / Policy / Exec / Op / Export 六类（docs/API-REFERENCE.md §6.1）。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CoreError {
    /// 配置读写与枚举校验错误。
    #[error("config error: {0}")]
    ConfigError(ErrorDetail),
    /// 扫描数据源错误。
    #[error("scan error: {0}")]
    ScanError(ErrorDetail),
    /// 安全策略网关拒绝。
    #[error("policy error: {0}")]
    PolicyError(ErrorDetail),
    /// 外部命令执行错误。
    #[error("exec error: {0}")]
    ExecError(ErrorDetail),
    /// 受保护操作执行错误。
    #[error("op error: {0}")]
    OpError(ErrorDetail),
    /// 导出错误。
    #[error("export error: {0}")]
    ExportError(ErrorDetail),
}

impl CoreError {
    /// 按错误码域名（`config.`/`scan.`/`policy.`，其余归 `OpError`）分派到对应变体。
    ///
    /// 前缀与错误码表不一致时会在单测 `all_codes_map_to_expected_variant` 暴露。
    #[must_use]
    pub fn new(
        code: ErrorCode,
        op: &'static str,
        target: impl Into<String>,
        hint_key: &'static str,
        message: impl Into<String>,
    ) -> Self {
        let detail = ErrorDetail::new(code, op, target, hint_key, message);
        if code.stable.starts_with("config.") {
            Self::ConfigError(detail)
        } else if code.stable.starts_with("scan.") {
            Self::ScanError(detail)
        } else if code.stable.starts_with("policy.") {
            Self::PolicyError(detail)
        } else {
            Self::OpError(detail)
        }
    }

    /// 结构化负载（日志字段与 UI 映射的唯一来源）。
    #[must_use]
    pub fn detail(&self) -> &ErrorDetail {
        match self {
            Self::ConfigError(d) | Self::ScanError(d) | Self::PolicyError(d) => d,
            Self::ExecError(d) | Self::OpError(d) | Self::ExportError(d) => d,
        }
    }

    /// 稳定错误码。
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        self.detail().code
    }

    /// 日志字段 `op`。
    #[must_use]
    pub fn op(&self) -> &'static str {
        self.detail().op
    }

    /// 日志字段 `target`。
    #[must_use]
    pub fn target(&self) -> &str {
        &self.detail().target
    }

    /// 建议动作 i18n 键。
    #[must_use]
    pub fn hint_key(&self) -> &'static str {
        self.detail().hint_key
    }
}

#[cfg(test)]
mod tests;
