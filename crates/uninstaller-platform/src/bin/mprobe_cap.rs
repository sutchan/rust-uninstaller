use std::io::Write;

use uninstaller_platform::WindowsProvider;

const LOG: &str = "E:\\Github\\rust-uninstaller\\.tmp\\cap.log";

fn log(msg: &str) {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG)
        .unwrap();
    writeln!(f, "{msg}").unwrap();
    f.flush().unwrap();
}

fn main() {
    let stage = std::env::args().nth(1).unwrap_or_default();
    let _ = std::fs::remove_file(LOG);
    log(&format!("start {stage}"));
    match stage.as_str() {
        "cap" => {
            use uninstaller_core::provider::PlatformProvider;
            let p = WindowsProvider::new();
            log(&format!("provider caps={:?}", p.capabilities()));
        }
        _ => {
            use uninstaller_platform::capabilities::probe as pb;
            let v = match stage.as_str() {
                "reg" => pb::registry_uninstall_readable(),
                "msi" => pb::msi_enumeration_available(),
                "store" => pb::store_activation_available(),
                "startup" => pb::startup_approved_key_exists(),
                "etw" => pb::etw_start_trace_available().0,
                "ts" => pb::task_scheduler_connectable(),
                "rm" => pb::restart_manager_session_available(),
                "job" => pb::job_object_available(),
                "dpi" => pb::per_monitor_dpi_export_present(),
                "elev" => pb::current_process_elevated(),
                _ => {
                    log("unknown");
                    return;
                }
            };
            log(&format!("{stage}={v}"));
        }
    }
    log("done");
}
