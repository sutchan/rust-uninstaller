// crates/uninstaller-core/src/provider/records_system.rs v0.1.0
//! Provider 侧系统记录类型：服务、COM、Shell、任务计划、追踪作用域、提权状态与取消令牌。

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// 服务/驱动记录（只读查询结果）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServiceRecord {
    /// 服务名（`QueryServiceConfig` 的 `lpServiceName`）。
    pub name: String,
    /// 显示名。
    pub display_name: String,
    /// 启动类型（`manual` / `auto` / `disabled` / `boot` / `system`）。
    pub start_type: String,
    /// 当前状态（`running` / `stopped` / `start_pending` / `stop_pending`）。
    pub state: String,
    /// 映像路径（`ImagePath`）。
    pub image_path: String,
    /// 是否驱动（内核驱动服务）。
    pub is_driver: bool,
}

/// COM 注册记录（只读枚举结果）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComRecord {
    /// CLSID（`{...}` 大写）。
    pub clsid: String,
    /// 友好名（`Default` 值，可缺）。
    pub name: String,
    /// `InprocServer32` 指向的 DLL。
    pub inproc_server: Option<String>,
    /// `LocalServer32` 可执行文件。
    pub local_server: Option<String>,
    /// 关联 ProgID。
    pub prog_id: Option<String>,
}

/// COM 枚举过滤条件（字段为 `None` 表示不限制）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComFilter {
    /// 按 CLSID 精确过滤。
    pub clsid: Option<String>,
    /// 按友好名包含过滤（不区分大小写）。
    pub name_contains: Option<String>,
    /// 按服务端路径包含过滤（不区分大小写）。
    pub server_path_contains: Option<String>,
}

/// 快捷方式解析结果。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShortcutRecord {
    /// `.lnk` 文件路径。
    pub lnk_path: String,
    /// 目标路径。
    pub target: String,
    /// 参数。
    pub args: String,
    /// 工作目录。
    pub working_dir: String,
    /// 图标位置。
    pub icon_location: String,
}

/// 文件关联记录。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssocRecord {
    /// ProgID。
    pub prog_id: String,
    /// 扩展名（如 `.txt`）。
    pub extension: String,
    /// 打开命令。
    pub command: String,
}

/// 计划任务记录。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TaskRecord {
    /// 任务路径（如 `\Microsoft\Windows\Foo`）。
    pub path: String,
    /// 任务名。
    pub name: String,
    /// 是否启用。
    pub enabled: bool,
    /// 动作程序路径。
    pub action: String,
    /// 动作参数。
    pub args: String,
    /// 作者。
    pub author: String,
}

/// 新建计划任务规格（`task_create`；不含任意脚本，只有固定模板字段）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TaskSpec {
    /// 任务路径（含 `\` 前缀与任务名）。
    pub task_path: String,
    /// 执行程序（固定为程序自身的延迟删除入口）。
    pub command: String,
    /// 参数列表。
    pub args: Vec<String>,
    /// 触发描述（固定模板，如 `onstart` / `onlogon`）。
    pub trigger: String,
    /// 是否以 SYSTEM 身份运行（重启后延迟删除需要）。
    pub run_as_system: bool,
}

/// 追踪会话作用域。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TraceScope {
    /// 会话名（Win8+ 冲突时可换名重试；Win7 `NT Kernel Logger` 固定名）。
    pub session_name: String,
    /// 关键字位/提供者列表标识（由实现固化，M4 填实）。
    pub keywords: Vec<String>,
    /// 关联进程 PID 列表（子安装器树）。
    pub pids: Vec<u32>,
    /// JSONL 输出目录。
    pub output_dir: Option<PathBuf>,
}

/// 提权/只读状态（D5 方案 A：安装版 `requireAdministrator`，asInvoker 形态只读降级）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ElevationState {
    /// 已提权（管理员）。
    Elevated,
    /// 未提权但可请求提权（标准安装版；UAC 拒绝时进程不会启动）。
    #[default]
    Standard,
    /// asInvoker 只读降级形态（便携版 / 策略禁止提权）：写操作 100% 拦截并给出原因。
    ReadOnly,
}

/// 协作式取消令牌（`clone` 共享同一标志位）。
#[derive(Clone, Debug, Default)]
pub struct CancelToken {
    flag: Arc<AtomicBool>,
}

impl CancelToken {
    /// 新建未取消的令牌。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 请求取消（幂等）。
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    /// 是否已请求取消。
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use crate::provider::records_ops::OpOutcome;

    use super::CancelToken;

    #[test]
    fn cancel_token_is_shared_between_clones() {
        let token = CancelToken::new();
        let clone = token.clone();
        assert!(!token.is_cancelled());
        clone.cancel();
        assert!(token.is_cancelled());
    }

    #[test]
    fn op_outcome_constructors_carry_semantics() {
        let ok = OpOutcome::success();
        assert!(ok.ok && ok.error.is_none() && !ok.deferred_reboot);
        assert!(OpOutcome::not_found().ok);
        let deferred = OpOutcome::deferred();
        assert!(deferred.ok && deferred.deferred_reboot);
        let default = OpOutcome::default();
        assert!(!default.ok);
    }
}
