// crates/uninstaller-core/src/types/error_kind.rs v0.1.0
//! 错误种类与错误码字符串的归一（docs/DATA-MODEL.md §2.7 `ErrorKind`、§9.7）。

use serde::{Deserialize, Serialize};

/// 面向存储与日志的错误种类（与 `ErrorCode` 的稳定字符串互补）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// 访问被拒（`0x80070005`）。
    AccessDenied,
    /// 文件被占用（`0x80070020`）。
    SharingViolation,
    /// 目标不存在（`0x80070002`）。
    NotFound,
    /// 目标已存在（`0x800700B7`）。
    AlreadyExists,
    /// 服务正在运行（`0x80070426`）。
    ServiceRunning,
    /// 磁盘空间不足（`0x80070070`）。
    DiskFull,
    /// 数据无效（`0x8007000D`）。
    InvalidData,
    /// 当前系统不支持（`0x80070032`）。
    UnsupportedOs,
    /// 用户取消（`0x800704C7`）。
    Cancelled,
    /// 超时。
    Timeout,
    /// 命中保护规则。
    Protected,
    /// 其他/未知。
    Unknown,
}

impl ErrorKind {
    /// 由 Win32 错误原值推导种类（日志与详情区归类用）。
    #[must_use]
    pub fn from_raw(raw: u32) -> Self {
        match raw & 0xFFFF {
            0x0005 => Self::AccessDenied,
            0x0020 => Self::SharingViolation,
            0x0002 => Self::NotFound,
            0x00B7 => Self::AlreadyExists,
            0x0426 => Self::ServiceRunning,
            0x0070 => Self::DiskFull,
            0x000D => Self::InvalidData,
            0x0032 => Self::UnsupportedOs,
            0x04C7 => Self::Cancelled,
            _ => Self::Unknown,
        }
    }
}
