use std::io::Write;

use windows::Win32::System::ApplicationInstallationAndServicing::{
    MsiEnumProductsW, MsiGetProductInfoW,
};
use windows_core::PWSTR;

const LOG: &str = "E:\\Github\\rust-uninstaller\\.tmp\\probe.log";

fn log(msg: &str) {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG)
        .unwrap();
    writeln!(f, "{msg}").unwrap();
    f.flush().unwrap();
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_property(product_code: &str, property: &str) -> Option<String> {
    let mut buf = [0u16; 512];
    let mut len = 512u32;
    let code = to_wide(product_code);
    let prop = to_wide(property);
    log(&format!(
        "  prop begin {property} code_len={} buf=512",
        code.len()
    ));
    let status = unsafe {
        MsiGetProductInfoW(
            PWSTR::from_raw(code.as_ptr().cast_mut()),
            PWSTR::from_raw(prop.as_ptr().cast_mut()),
            Some(PWSTR::from_raw(buf.as_mut_ptr())),
            Some(&mut len),
        )
    };
    log(&format!("  prop status={status} len={len}"));
    if status != 0 {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

fn main() {
    let _ = std::fs::remove_file(LOG);
    log("start");
    let mut index = 0u32;
    loop {
        let mut guid = [0u16; 40];
        log(&format!("enum {index}"));
        let status = unsafe { MsiEnumProductsW(index, PWSTR::from_raw(guid.as_mut_ptr())) };
        if status != 0 {
            log(&format!("enum end status={status}"));
            break;
        }
        let end = guid.iter().position(|&c| c == 0).unwrap_or(guid.len());
        let code = String::from_utf16_lossy(&guid[..end]);
        log(&format!("  code={code}"));
        let _ = read_property(&code, "ProductName");
        let _ = read_property(&code, "Publisher");
        let _ = read_property(&code, "ProductVersion");
        let _ = read_property(&code, "InstallLocation");
        index = index.saturating_add(1);
    }
    log("done");
}
