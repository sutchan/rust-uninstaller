// crates/uninstaller-core/src/provider.rs v0.1.0
//! `PlatformProvider` 体系（docs/ARCHITECTURE.md §7.1、docs/API-REFERENCE.md §3.1）。
//!
//! core 只定义 trait；Windows 实现在 `uninstaller-platform`，单测替代为
//! `FakePlatformProvider`（`#[cfg(test)]` 或 `test-support` feature，见 [`fake`]）。
//! 错误约定（N-01）：不设 `PlatformError`，trait 方法统一返回 `Result<T, CoreError>`；
//! 可降级的数据源返回结果结构体（[`StoreScanOutcome`]）并在字段中携带降级原因。
//!
//! 约束：
//! 1. **写操作只在 [`ProtectedOps`]**，其余 Provider 只读；
//! 2. [`ElevationProvider`] 无 `run_elevated_op`（D6 废除单动作提权子进程）；
//! 3. [`ProtectedOps`] 入参只能是 [`SafePath`] / [`SafeRegKey`]（纯词法新类型，构造即校验，E-11）。

pub mod records;
pub mod records_ops;
pub mod records_system;

#[cfg(any(test, feature = "test-support"))]
pub mod contract_tests;
#[cfg(any(test, feature = "test-support"))]
pub mod fake;

#[cfg(test)]
mod tests_contract;

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::errors::CoreError;
use crate::policy::safe::{SafePath, SafeRegKey};
use crate::types::pending::PendingDeleteEntry;
use crate::types::trace::{TraceRecord, TraceSession};
use crate::types::trace_enums::DegradeReason;

pub use records::{
    IconData, IconSpec, LockInfo, PlatformCapabilities, ProcessInfo, RawAppRecord,
    StoreScanOutcome, SystemPaths, Timestamp,
};
pub use records_ops::{DeleteOptions, OpOutcome, ParsedCommand, RunOutcome, ShellVerb};
pub use records_system::{
    AssocRecord, CancelToken, ComFilter, ComRecord, ElevationState, ServiceRecord, ShortcutRecord,
    TaskRecord, TaskSpec, TraceScope,
};

/// 顶层入口：能力、时钟与系统路径。
pub trait PlatformProvider {
    /// 能力探测结果（以探测为准，不得比较版本号字符串，ADR-010）。
    fn capabilities(&self) -> PlatformCapabilities;
    /// 可注入时钟（规则单测使用固定时钟）。
    fn clock(&self) -> &dyn Clock;
    /// 系统目录根（受保护表与数据根计算的输入）。
    fn paths(&self) -> SystemPaths;
}

/// 应用数据源枚举（注册表三视图、MSI 产品、Store 包）。
pub trait AppSourceProvider {
    /// 三视图卸载键：HKLM 64 位、`Wow6432Node`（32 位）、HKCU。
    fn scan_registry_views(&self) -> Vec<RawAppRecord>;
    /// MSI 产品（`MsiEnumProductsW`）。
    fn scan_msi_products(&self) -> Vec<RawAppRecord>;
    /// Store 包；不可用时在 [`StoreScanOutcome`] 中降级，不返回假成功空列表。
    fn scan_store_packages(&self) -> StoreScanOutcome;
}

/// 图标提取与缓存目录（懒加载；内存 LRU 上限 64MB）。
pub trait IconProvider {
    /// 按规格提取图标；失败返回 `None` 并回退默认图标（记 `scan.icon_failed`）。
    fn extract_icon(&self, spec: &IconSpec) -> Option<IconData>;
    /// 磁盘图标缓存目录（位于数据根下，不硬编码系统路径）。
    fn cache_dir(&self) -> PathBuf;
}

/// 进程枚举、占用检测与终止。
pub trait ProcessProvider {
    /// 当前进程快照（Toolhelp32）。
    fn list_processes(&self) -> Vec<ProcessInfo>;
    /// 占用检测：优先 Restart Manager，失败回退 `CreateFileW(share=0)`。
    fn who_locks(&self, paths: &[PathBuf]) -> Vec<LockInfo>;
    /// 进程映像路径（受限时 `None`）。
    fn image_path(&self, pid: u32) -> Option<PathBuf>;
    /// 终止进程（受保护进程必须拒绝）。
    fn terminate(&self, pid: u32) -> Result<(), CoreError>;
}

/// 卸载器与外部动作执行（必须经 Job Object 隔离）。
pub trait CommandRunner {
    /// 受监督执行（`CREATE_SUSPENDED` → Assign → Resume）；不以退出码单独判定成功。
    fn run_supervised(
        &self,
        cmd: &ParsedCommand,
        timeout: Duration,
        cancel: &CancelToken,
    ) -> RunOutcome;
    /// Shell 执行/跳转（浏览器打开、runas 重新启动）。
    fn shell_exec(&self, target: &str, verb: ShellVerb) -> Result<(), CoreError>;
}

/// 受保护写操作执行端（唯一写路径的执行者，12 个方法）。
pub trait ProtectedOps {
    /// 删除文件/目录（每次写前由执行端做 I/O 复核：最终路径 + 重解析点逐级）。
    fn delete_files(&self, paths: &[SafePath], opts: &DeleteOptions) -> Vec<OpOutcome>;
    /// 删除注册表键（先按配置导出 `.reg` 备份，备份失败即中止该分支）。
    fn delete_registry_key(&self, key: &SafeRegKey) -> OpOutcome;
    /// 删除注册表值。
    fn delete_registry_value(&self, key: &SafeRegKey, name: &str) -> OpOutcome;
    /// 导出 `.reg` 备份到 `dir`，返回备份文件路径。
    fn export_reg_backup(&self, key: &SafeRegKey, dir: &Path) -> Result<PathBuf, CoreError>;
    /// 停止服务。
    fn service_stop(&self, name: &str) -> OpOutcome;
    /// 删除服务。
    fn service_delete(&self, name: &str) -> OpOutcome;
    /// 取消固定（开始菜单/任务栏）。
    fn unpin(&self, lnk: &SafePath) -> OpOutcome;
    /// 删除 ProgID 文件关联。
    fn assoc_delete(&self, prog_id: &str) -> OpOutcome;
    /// 启/停计划任务。
    fn task_enable(&self, path: &str, enabled: bool) -> OpOutcome;
    /// 删除计划任务。
    fn task_delete(&self, path: &str) -> OpOutcome;
    /// 创建计划任务（重启后延迟删除清理任务等）。
    fn task_create(&self, spec: &TaskSpec) -> OpOutcome;
    /// 登记延迟删除（返回带状态回执的条目）。
    fn schedule_pending_delete(&self, entries: &[PendingDeleteEntry]) -> Vec<PendingDeleteEntry>;
}

/// 服务枚举与查询（只读；写一律经 [`ProtectedOps`]）。
pub trait ServiceProvider {
    /// 枚举全部服务与驱动。
    fn enum_services(&self) -> Vec<ServiceRecord>;
    /// 按服务名查询。
    fn query_service(&self, name: &str) -> Option<ServiceRecord>;
}

/// COM 组件枚举（只读）。
pub trait ComProvider {
    /// 枚举 COM 注册（CLSID / InprocServer32 / ProgID）。
    fn enum_com(&self, filter: &ComFilter) -> Vec<ComRecord>;
}

/// Shell 快捷方式与文件关联查询（只读）。
pub trait ShellProvider {
    /// 解析 `.lnk` 目标。
    fn resolve_shortcut(&self, lnk: &SafePath) -> Option<ShortcutRecord>;
    /// 枚举 ProgID 关联。
    fn enum_associations(&self, prog_id: &str) -> Vec<AssocRecord>;
}

/// 任务计划枚举与查询（只读）。
pub trait SchedulerProvider {
    /// 枚举计划任务。
    fn enum_tasks(&self) -> Vec<TaskRecord>;
    /// 按任务路径查询。
    fn query_task(&self, path: &str) -> Option<TaskRecord>;
}

/// ETW 追踪会话（会话冲突不得静默降级，降级必须可查询）。
pub trait TraceProvider {
    /// 启动追踪会话（Win8+ 会话冲突换名重试 2 次后降级；Win7 `NT Kernel Logger` 不重试）。
    fn start_session(&self, scope: &TraceScope) -> Result<TraceSession, CoreError>;
    /// 拉取新记录（非阻塞）。
    fn poll(&self) -> Vec<TraceRecord>;
    /// 停止会话并落盘。
    fn stop(&self);
    /// 本次会话的降级原因（空表示无降级）。
    fn degradations(&self) -> Vec<DegradeReason>;
}

/// 提权状态与自提权（**无 `run_elevated_op`**，D5 方案 A / D6）。
pub trait ElevationProvider {
    /// 当前提权/只读状态。
    fn elevation_state(&self) -> ElevationState;
    /// 以管理员身份重新启动（仅服务「以管理员身份重新启动」按钮）。
    fn relaunch_elevated(&self, args: &[String]) -> Result<(), CoreError>;
}

/// 可注入时钟（核心规则不得直接读系统时钟）。
pub trait Clock {
    /// 当前 UTC 时间戳（格式见 [`Timestamp`]）。
    fn now_utc(&self) -> Timestamp;
}

/// P3 条件能力：minifilter / 注册表回调对追踪覆盖度的增强（未签名/未验证不得加载）。
pub trait TraceEnhancer {
    /// 增强是否可用（不可用时直接回退 ETW）。
    fn is_available(&self) -> bool;
    /// 启动增强捕获。
    fn start(&self, scope: &TraceScope) -> Result<(), CoreError>;
    /// 拉取增强记录。
    fn poll(&self) -> Vec<TraceRecord>;
    /// 停止增强捕获。
    fn stop(&self);
}

/// 固定时钟（单测替代：`now_utc` 恒返回 `now`）。
#[derive(Clone, Copy, Debug, Default)]
pub struct FixedClock {
    /// 固定时间戳。
    pub now: Timestamp,
}

impl Clock for FixedClock {
    fn now_utc(&self) -> Timestamp {
        self.now
    }
}
