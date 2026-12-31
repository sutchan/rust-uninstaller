// crates/uninstaller-core/src/provider/records_ops.rs v0.1.0
//! Provider 侧执行记录类型：卸载命令、受监督执行结局、删除选项、操作结果与 Shell 动作。

use crate::errors::CoreError;

/// 解析后的卸载命令（`docs/DATA-MODEL.md` §2.4）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCommand {
    /// 可执行文件（已去引号）。
    pub exe: String,
    /// 参数列表（按 Windows 命令行规则拆分）。
    pub args: Vec<String>,
    /// 可执行文件在当前系统上是否存在。
    pub resolved_exe_exists: bool,
}

/// 受监督执行的结局（不以退出码单独判定成功）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunOutcome {
    /// 进程退出码（超时/启动失败时为 `None`）。
    pub exit_code: Option<i32>,
    /// 是否超时（D7：默认暂停等待用户选择，不自动破坏）。
    pub timed_out: bool,
    /// 是否被用户取消。
    pub cancelled: bool,
    /// Job Object 是否整树终止。
    pub job_terminated: bool,
    /// 实际耗时（毫秒）。
    pub duration_ms: u32,
}

/// 删除选项。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeleteOptions {
    /// 目录自底向上递归删除（顺序固定，ADR-009）。
    pub recursive: bool,
    /// 目标不存在视为成功（幂等，NFR-07）。
    pub treat_missing_as_ok: bool,
}

impl Default for DeleteOptions {
    fn default() -> Self {
        Self {
            recursive: true,
            treat_missing_as_ok: true,
        }
    }
}

/// 单项受保护操作的结果。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpOutcome {
    /// 是否成功（不存在且幂等视为成功）。
    pub ok: bool,
    /// 失败原因（`ok == false` 时必有稳定错误码）。
    pub error: Option<CoreError>,
    /// 是否已登记延迟删除（重启后完成）。
    pub deferred_reboot: bool,
}

impl OpOutcome {
    /// 成功。
    #[must_use]
    pub fn success() -> Self {
        Self {
            ok: true,
            error: None,
            deferred_reboot: false,
        }
    }

    /// 目标不存在（幂等成功）。
    #[must_use]
    pub fn not_found() -> Self {
        Self::success()
    }

    /// 已登记延迟删除（`ok = true` + `deferred_reboot = true`）。
    #[must_use]
    pub fn deferred() -> Self {
        Self {
            ok: true,
            error: None,
            deferred_reboot: true,
        }
    }

    /// 失败（携带稳定错误码）。
    #[must_use]
    pub fn failed(error: CoreError) -> Self {
        Self {
            ok: false,
            error: Some(error),
            deferred_reboot: false,
        }
    }
}

/// Shell 动作类型（`shell_exec`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShellVerb {
    /// 默认打开（浏览器跳转、打开目录）。
    Open,
    /// 以管理员身份运行（`runas`）。
    RunAs,
}
