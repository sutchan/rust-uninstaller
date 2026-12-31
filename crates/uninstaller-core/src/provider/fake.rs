// crates/uninstaller-core/src/provider/fake.rs v0.1.0
//! `FakePlatformProvider`：单测与契约测试用平台替代（docs/API-REFERENCE.md §3.3、
//! docs/QA-PLAN.md §2.1 L1）。使 core 规则单测可在任意平台（含 Linux runner）运行。
//!
//! 所有字段 `pub` 供测试预置；写操作只记录调用序列，不产生任何系统副作用。
//! 受保护写操作与只读查询的实现见同目录 `fake_ops.rs`。

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use crate::errors::CoreError;
use crate::types::trace::TraceRecord;
use crate::types::trace_enums::DegradeReason;

#[path = "fake_ops.rs"]
mod fake_ops;
#[path = "fake_query.rs"]
mod fake_query;

use super::records::{
    IconData, IconSpec, LockInfo, PlatformCapabilities, ProcessInfo, RawAppRecord,
    StoreScanOutcome, SystemPaths, Timestamp,
};
use super::records_ops::{ParsedCommand, RunOutcome, ShellVerb};
use super::records_system::{
    AssocRecord, CancelToken, ComRecord, ElevationState, ServiceRecord, ShortcutRecord, TaskRecord,
};
use super::{
    AppSourceProvider, Clock, CommandRunner, IconProvider, PlatformProvider, ProcessProvider,
};

/// 单测用平台替代（默认全部能力为假、空数据、时钟为 0）。
#[derive(Default)]
pub struct FakePlatformProvider {
    /// 能力探测结果。
    pub capabilities: PlatformCapabilities,
    /// 系统目录根（默认为空 `PathBuf`，测试按需设置）。
    pub paths: SystemPaths,
    /// 固定时钟时间戳。
    pub now: Timestamp,
    /// 注册表三视图记录。
    pub registry_records: Vec<RawAppRecord>,
    /// MSI 产品记录。
    pub msi_records: Vec<RawAppRecord>,
    /// Store 扫描结果。
    pub store_outcome: StoreScanOutcome,
    /// 图标缓存目录。
    pub cache_dir: PathBuf,
    /// 图标库（按 `IconSpec.source_path` 检索）。
    pub icons: HashMap<String, IconData>,
    /// 进程快照。
    pub processes: Vec<ProcessInfo>,
    /// 占用信息。
    pub locks: Vec<LockInfo>,
    /// PID → 映像路径。
    pub image_paths: HashMap<u32, PathBuf>,
    /// 受监督执行的调用记录。
    pub commands: RefCell<Vec<ParsedCommand>>,
    /// `shell_exec` 的调用记录。
    pub shell_calls: RefCell<Vec<(String, ShellVerb)>>,
    /// 受监督执行的固定返回值。
    pub run_outcome: RunOutcome,
    /// 服务记录。
    pub services: Vec<ServiceRecord>,
    /// COM 记录。
    pub com_records: Vec<ComRecord>,
    /// 快捷方式（按 `SafePath::compare_key` 检索）。
    pub shortcuts: HashMap<String, ShortcutRecord>,
    /// 关联（按 ProgID 检索）。
    pub associations: HashMap<String, Vec<AssocRecord>>,
    /// 计划任务记录。
    pub tasks: Vec<TaskRecord>,
    /// 提权状态。
    pub elevation: ElevationState,
    /// `relaunch_elevated` 的调用记录。
    pub relaunch_calls: RefCell<Vec<Vec<String>>>,
    /// 追踪降级原因。
    pub trace_degradations: Vec<DegradeReason>,
    /// `poll()` 待返回的追踪记录。
    pub trace_records: RefCell<Vec<TraceRecord>>,
    /// `start_session` 的调用记录。
    pub trace_scopes: RefCell<Vec<super::TraceScope>>,
    /// `stop()` 是否已调用。
    pub trace_stopped: RefCell<bool>,
    /// 受保护写操作的调用记录（`方法名 目标`）。
    pub ops_log: RefCell<Vec<String>>,
}

impl FakePlatformProvider {
    /// 新建默认替代（等价于 `FakePlatformProvider::default()`）。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl PlatformProvider for FakePlatformProvider {
    fn capabilities(&self) -> PlatformCapabilities {
        self.capabilities.clone()
    }

    fn clock(&self) -> &dyn Clock {
        self
    }

    fn paths(&self) -> SystemPaths {
        self.paths.clone()
    }
}

impl Clock for FakePlatformProvider {
    fn now_utc(&self) -> Timestamp {
        self.now
    }
}

impl AppSourceProvider for FakePlatformProvider {
    fn scan_registry_views(&self) -> Vec<RawAppRecord> {
        self.registry_records.clone()
    }

    fn scan_msi_products(&self) -> Vec<RawAppRecord> {
        self.msi_records.clone()
    }

    fn scan_store_packages(&self) -> StoreScanOutcome {
        self.store_outcome.clone()
    }
}

impl IconProvider for FakePlatformProvider {
    fn extract_icon(&self, spec: &IconSpec) -> Option<IconData> {
        self.icons.get(&spec.source_path).cloned()
    }

    fn cache_dir(&self) -> PathBuf {
        self.cache_dir.clone()
    }
}

impl ProcessProvider for FakePlatformProvider {
    fn list_processes(&self) -> Vec<ProcessInfo> {
        self.processes.clone()
    }

    fn who_locks(&self, paths: &[PathBuf]) -> Vec<LockInfo> {
        paths
            .iter()
            .filter_map(|p| self.locks.iter().find(|l| l.path == *p).cloned())
            .collect()
    }

    fn image_path(&self, pid: u32) -> Option<PathBuf> {
        self.image_paths.get(&pid).cloned()
    }

    fn terminate(&self, pid: u32) -> Result<(), CoreError> {
        if self.processes.iter().any(|p| p.pid == pid) {
            Ok(())
        } else {
            Err(CoreError::new(
                crate::errors::ErrorCode::OP_NOT_FOUND,
                "terminate_process",
                pid.to_string(),
                "hint.refresh_list",
                "目标进程不存在",
            ))
        }
    }
}

impl CommandRunner for FakePlatformProvider {
    fn run_supervised(
        &self,
        cmd: &ParsedCommand,
        _timeout: Duration,
        _cancel: &CancelToken,
    ) -> RunOutcome {
        self.commands.borrow_mut().push(cmd.clone());
        self.run_outcome.clone()
    }

    fn shell_exec(&self, target: &str, verb: ShellVerb) -> Result<(), CoreError> {
        self.shell_calls
            .borrow_mut()
            .push((target.to_string(), verb));
        Ok(())
    }
}
