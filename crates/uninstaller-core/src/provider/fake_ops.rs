// crates/uninstaller-core/src/provider/fake_ops.rs v0.1.0
//! `FakePlatformProvider` 的受保护写操作与只读查询实现（`ProtectedOps`、服务/COM/Shell/
//! 任务计划/追踪/提权）。所有方法只记录调用，不产生系统副作用。

use std::path::{Path, PathBuf};

use crate::errors::{CoreError, ErrorCode};
use crate::policy::safe::{SafePath, SafeRegKey};
use crate::types::pending::PendingDeleteEntry;
use crate::types::trace::{TraceRecord, TraceSession};
use crate::types::trace_enums::{DegradeReason, TraceProviderKind, TraceSessionStatus};

use super::fake::FakePlatformProvider;
use super::records::{DeleteOptions, OpOutcome};
use super::records_system::{AssocRecord, ComFilter, ComRecord, ServiceRecord, ShortcutRecord, TaskRecord, TaskSpec, TraceScope};
use super::{ComProvider, ElevationProvider, ProtectedOps, SchedulerProvider, ServiceProvider, ShellProvider, TraceProvider};

impl ProtectedOps for FakePlatformProvider {
    fn delete_files(&self, paths: &[SafePath], _opts: &DeleteOptions) -> Vec<OpOutcome> {
        let mut log = self.ops_log.borrow_mut();
        paths
            .iter()
            .map(|p| {
                log.push(format!("delete_files {}", p.as_str()));
                OpOutcome::success()
            })
            .collect()
    }

    fn delete_registry_key(&self, key: &SafeRegKey) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("delete_registry_key {}", key.as_str()));
        OpOutcome::success()
    }

    fn delete_registry_value(&self, key: &SafeRegKey, name: &str) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("delete_registry_value {} :: {name}", key.as_str()));
        OpOutcome::success()
    }

    fn export_reg_backup(&self, key: &SafeRegKey, dir: &Path) -> Result<PathBuf, CoreError> {
        let seq = self.ops_log.borrow().len();
        self.ops_log.borrow_mut().push(format!("export_reg_backup {}", key.as_str()));
        Ok(dir.join(format!("{seq}-fake.reg")))
    }

    fn service_stop(&self, name: &str) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("service_stop {name}"));
        OpOutcome::success()
    }

    fn service_delete(&self, name: &str) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("service_delete {name}"));
        OpOutcome::success()
    }

    fn unpin(&self, lnk: &SafePath) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("unpin {}", lnk.as_str()));
        OpOutcome::success()
    }

    fn assoc_delete(&self, prog_id: &str) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("assoc_delete {prog_id}"));
        OpOutcome::success()
    }

    fn task_enable(&self, path: &str, enabled: bool) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("task_enable {path} {enabled}"));
        OpOutcome::success()
    }

    fn task_delete(&self, path: &str) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("task_delete {path}"));
        OpOutcome::success()
    }

    fn task_create(&self, spec: &TaskSpec) -> OpOutcome {
        self.ops_log.borrow_mut().push(format!("task_create {}", spec.task_path));
        OpOutcome::success()
    }

    fn schedule_pending_delete(&self, entries: &[PendingDeleteEntry]) -> Vec<PendingDeleteEntry> {
        let mut log = self.ops_log.borrow_mut();
        entries
            .iter()
            .map(|e| {
                log.push(format!("schedule_pending_delete {}", e.path_or_key));
                e.clone()
            })
            .collect()
    }
}

impl ServiceProvider for FakePlatformProvider {
    fn enum_services(&self) -> Vec<ServiceRecord> {
        self.services.clone()
    }

    fn query_service(&self, name: &str) -> Option<ServiceRecord> {
        self.services.iter().find(|s| s.name.eq_ignore_ascii_case(name)).cloned()
    }
}

impl ComProvider for FakePlatformProvider {
    fn enum_com(&self, filter: &ComFilter) -> Vec<ComRecord> {
        self.com_records
            .iter()
            .filter(|r| {
                filter
                    .clsid
                    .as_ref()
                    .is_none_or(|c| r.clsid.eq_ignore_ascii_case(c))
                    && filter.name_contains.as_ref().is_none_or(|n| r.name.to_lowercase().contains(&n.to_lowercase()))
                    && filter.server_path_contains.as_ref().is_none_or(|p| {
                        r.inproc_server.as_ref().is_some_and(|s| s.to_lowercase().contains(&p.to_lowercase()))
                            || r.local_server.as_ref().is_some_and(|s| s.to_lowercase().contains(&p.to_lowercase()))
                    })
            })
            .cloned()
            .collect()
    }
}

impl ShellProvider for FakePlatformProvider {
    fn resolve_shortcut(&self, lnk: &SafePath) -> Option<ShortcutRecord> {
        self.shortcuts.get(&lnk.compare_key()).cloned()
    }

    fn enum_associations(&self, prog_id: &str) -> Vec<AssocRecord> {
        self.associations.get(prog_id).cloned().unwrap_or_default()
    }
}

impl SchedulerProvider for FakePlatformProvider {
    fn enum_tasks(&self) -> Vec<TaskRecord> {
        self.tasks.clone()
    }

    fn query_task(&self, path: &str) -> Option<TaskRecord> {
        self.tasks.iter().find(|t| t.path.eq_ignore_ascii_case(path)).cloned()
    }
}

impl ElevationProvider for FakePlatformProvider {
    fn elevation_state(&self) -> super::records_system::ElevationState {
        self.elevation
    }

    fn relaunch_elevated(&self, args: &[String]) -> Result<(), CoreError> {
        self.relaunch_calls.borrow_mut().push(args.to_vec());
        Ok(())
    }
}

impl TraceProvider for FakePlatformProvider {
    fn start_session(&self, scope: &TraceScope) -> Result<TraceSession, CoreError> {
        self.trace_scopes.borrow_mut().push(scope.clone());
        Ok(TraceSession {
            session_id: format!("fake-{}", scope.session_name),
            app_id: None,
            app_name_hint: None,
            setup_path: None,
            setup_args: Vec::new(),
            install_log_ref: None,
            started_at: self.now,
            ended_at: None,
            root_pid: 0,
            root_pid_created_at: 0,
            provider: TraceProviderKind::EtwModern,
            degraded: !self.trace_degradations.is_empty(),
            degradations: self.trace_degradations.clone(),
            record_count: 0,
            nested_children: Vec::new(),
            appended_to: None,
            status: TraceSessionStatus::Running,
        })
    }

    fn poll(&self) -> Vec<TraceRecord> {
        self.trace_records.borrow_mut().drain(..).collect()
    }

    fn stop(&self) {
        *self.trace_stopped.borrow_mut() = true;
    }

    fn degradations(&self) -> Vec<DegradeReason> {
        self.trace_degradations.clone()
    }
}

/// 测试辅助：构造失败结果（供外部契约测试复用）。
#[must_use]
pub fn op_failed(code: ErrorCode) -> OpOutcome {
    OpOutcome::failed(CoreError::new(code, "fake", "fake-target", "hint.retry", "fake failure"))
}
