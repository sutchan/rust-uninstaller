// crates/uninstaller-platform/src/capabilities.rs v0.1.0
//! 运行时能力探测（ADR-010、docs/ARCHITECTURE.md §15.5）。
//!
//! **不得比较 Windows 版本号字符串**：逐项以 API 是否实际可调用/返回成功为准，
//! 探测结果缓存于 `WindowsProvider.capabilities`，供日志头部与排障使用。

pub mod probe;

use uninstaller_core::provider::records::PlatformCapabilities;

/// 执行一次完整能力探测。
#[must_use]
pub fn probe_capabilities() -> PlatformCapabilities {
    let registry_uninstall = probe::registry_uninstall_readable();
    let msi = probe::msi_enumeration_available();
    let store_apps = probe::store_activation_available();
    let startup_approved = probe::startup_approved_key_exists();
    let (etw_modern, nt_kernel_logger) = probe::etw_start_trace_available();
    let task_scheduler = probe::task_scheduler_connectable();
    let restart_manager = probe::restart_manager_session_available();
    let nested_job = probe::job_object_available();
    let per_monitor_dpi = probe::per_monitor_dpi_export_present();
    let elevated = probe::current_process_elevated();
    let read_only = !elevated;
    PlatformCapabilities {
        registry_uninstall,
        msi,
        store_apps,
        startup_approved,
        etw_modern,
        nt_kernel_logger,
        task_scheduler,
        restart_manager,
        nested_job,
        per_monitor_dpi,
        elevated,
        read_only,
    }
}
