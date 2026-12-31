// crates/uninstaller-core/src/types/cleanup.rs v0.1.0
//! 残留/清理项类型（docs/DATA-MODEL.md §2.5、§3.3、§3.4）。

use serde::{Deserialize, Serialize};

use super::error_kind::ErrorKind;
use super::service::ServiceSnapshot;

/// 清理项种类。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupKind {
    /// 单个文件。
    File,
    /// 目录（自底向上删除）。
    Directory,
    /// 注册表键。
    RegistryKey,
    /// 注册表值。
    RegistryValue,
    /// 服务。
    Service,
    /// 驱动。
    Driver,
    /// COM 组件（CLSID 注册）。
    ComObject,
    /// 文件关联（ProgID/扩展名）。
    FileAssociation,
    /// 快捷方式。
    Shortcut,
    /// 计划任务。
    ScheduledTask,
}

/// 清理项来源：追踪（`traced`）或启发式（`heuristic`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupOrigin {
    /// 来自 Install Tracker 追踪记录。
    Traced,
    /// 来自启发式规则。
    Heuristic,
}

/// 风险级别（PRD FR-05 规则 3）：序列化为 `"safe"` / `"caution"` / `"critical"`。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    /// 可默认勾选（配合 `locked == false`）。
    Safe,
    /// 需人工勾选并二次确认。
    Caution,
    /// 需输入应用名确认（`critical && !locked`）；`locked` 时为禁止级。
    Critical,
}

/// 单项操作的执行结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpResult {
    /// 尚未执行。
    Pending,
    /// 执行成功。
    Done,
    /// 执行失败（`error_code` 必有）。
    Failed,
    /// 用户在复核窗口取消勾选（不进入删除队列，但写日志）。
    SkippedByUser,
    /// 已登记延迟删除（重启后完成）。
    DeferredReboot,
    /// 目标不存在（幂等视为成功）。
    NotFound,
}

/// 残留/清理项（复核树节点与清理计划条目的载体）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CleanupItem {
    /// `CleanupId`（UUID；批量合并后仍唯一）。
    pub id: String,
    /// 种类。
    pub kind: CleanupKind,
    /// 绝对路径（File/Directory）或全限定注册表键/服务名/CLSID。
    pub path_or_key: String,
    /// 注册表值名（`kind == RegistryValue` 时）。
    pub value_name: Option<String>,
    /// 来源（追踪或启发式）。
    pub origin: CleanupOrigin,
    /// 规则或追踪来源 ID（如 `risk.traced-exact`、`heur.basedir`）。
    pub rule_id: String,
    /// 原因 i18n 键（参数在 `reason_args`）。
    pub reason: String,
    /// 原因词条参数。
    pub reason_args: Vec<String>,
    /// 风险级别。
    pub risk: RiskLevel,
    /// 禁止级标记：命中保护表/用户排除列表时不可勾选、不可执行。
    pub locked: bool,
    /// 复核树勾选状态；默认 = `(risk == safe) && !locked && …`（§3.4）。
    pub selected: bool,
    /// 归属应用 ID。
    pub owner_app_id: String,
    /// 归属应用显示名。
    pub owner_app_name: String,
    /// 来源追踪会话 ID（`origin == Traced` 时必有）。
    pub trace_session_id: Option<String>,
    /// 文件项字节数；目录为估算和；注册表项为 `None`。
    pub size_bytes: Option<u64>,
    /// 扫描时是否存在。
    pub exists_at_scan: bool,
    /// 备份相对路径（`.reg` 文件或隔离区条目）。
    pub backup_ref: Option<String>,
    /// 执行后错误码（`0x` 十六进制）。
    pub error_code: Option<String>,
    /// 执行后错误种类。
    pub error_kind: Option<ErrorKind>,
    /// 执行结果。
    pub result: OpResult,
    /// 服务/驱动项的原状态快照。
    pub service_original_state: Option<ServiceSnapshot>,
    /// 合并去重时指向被合并的同路径项（保留溯源）。
    pub duplicate_of: Option<String>,
}
