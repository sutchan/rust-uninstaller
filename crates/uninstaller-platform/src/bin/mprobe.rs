// crates/uninstaller-platform/src/bin/mprobe.rs v0.1.1
//! 本机 MSI 枚举诊断工具（临时排查用，非发布入口）；仅向 .tmp/probe.log 写日志。
use std::io::Write;

use uninstaller_core::provider::AppSourceProvider;
use uninstaller_platform::WindowsProvider;
use windows::Win32::System::ApplicationInstallationAndServicing::{
    MsiEnumProductsW, MsiGetProductInfoW,
};
use windows_core::PWSTR;

const LOG: &str = "E:\\Github\\rust-uninstaller\\.tmp\\probe.log";

fn log(msg: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG)
    {
        let _ = writeln!(f, "{msg}");
        let _ = f.flush();
    }
}

fn main() {
    let stage = std::env::args().nth(1).unwrap_or_default();
    let _ = std::fs::remove_file(LOG);
    log(&format!("start stage={stage}"));
    let provider = WindowsProvider::new();
    log("provider ok");
    match stage.as_str() {
        "msienum" => {
            let mut i = 0u32;
            loop {
                let mut guid = [0u16; 40];
                let status = unsafe { MsiEnumProductsW(i, PWSTR::from_raw(guid.as_mut_ptr())) };
                log(&format!("enum i={i} status={status}"));
                if status != 0 || i > 4 {
                    break;
                }
                i += 1;
            }
        }
        "msiprop" => {
            let mut guid = [0u16; 40];
            let status = unsafe { MsiEnumProductsW(0, PWSTR::from_raw(guid.as_mut_ptr())) };
            log(&format!("enum0 status={status}"));
            if status == 0 {
                let mut code: Vec<u16> = guid.iter().copied().take_while(|&c| c != 0).collect();
                code.push(0);
                let mut prop: Vec<u16> = "ProductName".encode_utf16().collect();
                prop.push(0);
                let mut buf = [0u16; 512];
                let mut len = 512u32;
                let st = unsafe {
                    MsiGetProductInfoW(
                        PWSTR::from_raw(code.as_mut_ptr()),
                        PWSTR::from_raw(prop.as_mut_ptr()),
                        Some(PWSTR::from_raw(buf.as_mut_ptr())),
                        Some(&mut len),
                    )
                };
                log(&format!("prop status={st} len={len}"));
            }
        }
        "full2" => {
            let r = uninstaller_platform::registry::installer_products::scan_msi_products();
            log(&format!("direct records={}", r.records.len()));
        }
        _ => {
            let r = provider.scan_msi_products();
            log(&format!("msi records={}", r.len()));
        }
    }
    log("done");
}
