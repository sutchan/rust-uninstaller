// crates/uninstaller-core/src/types/trace.rs v0.1.0
//! 安装追踪会话与记录（docs/DATA-MODEL.md §2.6）。

use serde::{Deserialize, Serialize};

use super::trace_enums::{
    DegradeReason, TraceOp, TraceProviderKind, TraceRole, TraceSessionStatus, TraceTarget,
};

/// 追踪会话（`trace_sessions` 表对应结构）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TraceSession {
    /// 追踪会话 ID（UUID）。
    pub session_id: String,
    /// 关联的 `InstalledApp.id`（会话结束后匹配；未匹配为 `None`）。
    pub app_id: Option<String>,
    /// 会话启动时的应用名提示（安装器名/参数）。
    pub app_name_hint: Option<String>,
    /// 被追踪的安装程序路径。
    pub setup_path: Option<String>,
    /// 脱敏后的安装参数。
    pub setup_args: Vec<String>,
    /// `/install_log` 指定的日志文件引用（脱敏记录）。
    pub install_log_ref: Option<String>,
    /// 开始时间（UTC Unix 秒）。
    pub started_at: i64,
    /// 结束时间（UTC Unix 秒）。
    pub ended_at: Option<i64>,
    /// 根进程 PID。
    pub root_pid: u32,
    /// 根进程创建时间（PID 复用校验）。
    pub root_pid_created_at: i64,
    /// 使用的追踪提供者。
    pub provider: TraceProviderKind,
    /// 覆盖度是否不足（Win7 等）。
    pub degraded: bool,
    /// 降级原因列表。
    pub degradations: Vec<DegradeReason>,
    /// 已记录事件数。
    pub record_count: u32,
    /// 纳入会话的子安装器根 PID。
    pub nested_children: Vec<u32>,
    /// 追加模式：指向被追加的父会话 ID。
    pub appended_to: Option<String>,
    /// 会话状态。
    pub status: TraceSessionStatus,
}

/// 单条追踪记录（JSONL 每行一条）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TraceRecord {
    /// 记录 ID（UUID）。
    pub record_id: String,
    /// 所属会话 ID。
    pub session_id: String,
    /// 会话内自增序号。
    pub seq: u32,
    /// 事件时间（UTC Unix 秒）。
    pub ts: i64,
    /// 毫秒部分（0..=999）。
    pub ts_ms: u16,
    /// 操作类型。
    pub op: TraceOp,
    /// 目标类型。
    pub target: TraceTarget,
    /// 已规范化路径或注册表键；未解析时为原始相对名。
    pub path: String,
    /// 注册表值名。
    pub value_name: Option<String>,
    /// `Rename` 的源路径。
    pub old_path: Option<String>,
    /// 事件进程 PID。
    pub pid: u32,
    /// 事件线程 TID。
    pub tid: u32,
    /// 进程映像名（可解析时）。
    pub process_name: Option<String>,
    /// 嵌套合并：指向派生该进程的 `Create` 记录 `record_id`。
    pub parent_id: Option<String>,
    /// 进程角色。
    pub role: TraceRole,
    /// `false` = partial path（不作为默认勾选，按 D7 仍进清理清单）。
    pub resolved: bool,
    /// 是否部分解析（路径由父目录 + 相对名推测）。
    pub resolved_partial: bool,
}
