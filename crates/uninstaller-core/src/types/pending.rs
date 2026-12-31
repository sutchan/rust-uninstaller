// crates/uninstaller-core/src/types/pending.rs v0.1.0
//! 重启后延迟删除队列（docs/DATA-MODEL.md §2.8）。

use serde::{Deserialize, Serialize};

use super::error_kind::ErrorKind;

/// 延迟删除条目种类。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingKind {
    /// 文件（安装模式可登记 `MoveFileExW`）。
    File,
    /// 目录（只入自有队列，不依赖原生机制）。
    Directory,
    /// 注册表键。
    RegistryKey,
    /// 服务。
    Service,
}

/// 延迟删除条目状态：`queued` → `retried` → `done` / `failed`（`expired` 按保留期回收）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingState {
    /// 待处理。
    Queued,
    /// 已重试仍待处理。
    Retried,
    /// 已完成（回执）。
    Done,
    /// 失败（回执）。
    Failed,
    /// 超过保留期已过期。
    Expired,
}

/// `pending_deletes` 表条目。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PendingDeleteEntry {
    /// 条目 ID（UUID）。
    pub id: String,
    /// 归属卸载会话（可空：来自启动项或其他流程）。
    pub session_id: Option<String>,
    /// 条目种类。
    pub kind: PendingKind,
    /// 已规范化绝对路径（`\\?\` 前缀按需）或注册表键/服务名。
    pub path_or_key: String,
    /// 目录深度（删除排序用：深者先删）。
    pub depth: u16,
    /// 是否已调用 `MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`（仅 File 可置位）。
    pub native_registered: bool,
    /// 当前状态。
    pub state: PendingState,
    /// 已尝试次数。
    pub attempts: u16,
    /// 最后一次错误码（`0x` 十六进制）。
    pub last_error: Option<String>,
    /// 最后一次错误种类。
    pub error_kind: Option<ErrorKind>,
    /// 首次失败时间（UTC Unix 秒）。
    pub first_failed_at: i64,
    /// 完成时间（`state == Done` 时必有）。
    pub completed_at: Option<i64>,
    /// 备注（如 `in-use by PID 1234 (explorer.exe)`）。
    pub note: Option<String>,
}
