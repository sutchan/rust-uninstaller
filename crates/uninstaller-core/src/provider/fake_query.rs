// crates/uninstaller-core/src/provider/fake_query.rs v0.1.0
//! `FakePlatformProvider` 的只读查询实现（服务/COM/Shell/任务计划，只读、无副作用）。

use crate::policy::safe::SafePath;
use crate::provider::fake::FakePlatformProvider;
use crate::provider::records_system::{
    AssocRecord, ComFilter, ComRecord, ServiceRecord, ShortcutRecord, TaskRecord,
};
use crate::provider::{ComProvider, SchedulerProvider, ServiceProvider, ShellProvider};

impl ServiceProvider for FakePlatformProvider {
    fn enum_services(&self) -> Vec<ServiceRecord> {
        self.services.clone()
    }

    fn query_service(&self, name: &str) -> Option<ServiceRecord> {
        self.services
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(name))
            .cloned()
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
                    && filter
                        .name_contains
                        .as_ref()
                        .is_none_or(|n| r.name.to_lowercase().contains(&n.to_lowercase()))
                    && filter.server_path_contains.as_ref().is_none_or(|p| {
                        r.inproc_server
                            .as_ref()
                            .is_some_and(|s| s.to_lowercase().contains(&p.to_lowercase()))
                            || r.local_server
                                .as_ref()
                                .is_some_and(|s| s.to_lowercase().contains(&p.to_lowercase()))
                    })
            })
            .cloned()
            .collect()
    }
}

impl ShellProvider for FakePlatformProvider {
    fn resolve_shortcut(&self, lnk: &SafePath) -> Option<ShortcutRecord> {
        self.shortcuts.get(lnk.compare_key()).cloned()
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
        self.tasks
            .iter()
            .find(|t| t.path.eq_ignore_ascii_case(path))
            .cloned()
    }
}
