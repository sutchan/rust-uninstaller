// crates/uninstaller-platform/src/registry/installer_products.rs v0.1.0
//! Windows Installer 产品枚举（`MsiEnumProductsW` / `MsiGetProductInfoW`；§6.1）。
//!
//! 当 `msi.dll` 不可用或调用失败时返回带降级原因的空结果，不伪造「成功枚举 0 条」。

use uninstaller_core::errors::codes::SCAN_SOURCE_DEGRADED;
use uninstaller_core::provider::records::RawAppRecord;
use uninstaller_core::types::app::AppArch;
use uninstaller_core::types::group::{AppSource, AppSourceKind};
use windows::Win32::System::ApplicationInstallationAndServicing::{
    MsiEnumProductsW, MsiGetProductInfoW,
};
use windows_core::PWSTR;

use crate::registry::{RegistryDegradation, RegistryOutcome};
use crate::win::{from_wide_buf, to_wide};

const ERROR_SUCCESS: u32 = 0;
const ERROR_NO_MORE_ITEMS: u32 = 259;
const ERROR_MORE_DATA: u32 = 234;

/// 枚举 MSI 产品；单个产品字段异常只记 Warn 并继续。
#[must_use]
pub fn scan_msi_products() -> RegistryOutcome {
    let mut outcome = RegistryOutcome::default();
    let mut index = 0u32;
    loop {
        let mut guid = [0u16; 40];
        // SAFETY: guid 为 40 个元素的可写 UTF-16 缓冲区，MsiEnumProductsW 写入 NUL 结尾 GUID
        let status = unsafe { MsiEnumProductsW(index, PWSTR::from_raw(guid.as_mut_ptr())) };
        if status == ERROR_NO_MORE_ITEMS {
            break;
        }
        if status != ERROR_SUCCESS {
            outcome.degradations.push(RegistryDegradation {
                target: "MsiEnumProductsW".to_string(),
                code: SCAN_SOURCE_DEGRADED.stable,
                message: format!("MSI 产品枚举不可用，已降级为仅注册表键: win32={status}"),
            });
            break;
        }
        let product_code = from_wide_buf(&guid);
        if product_code.is_empty() {
            index = index.saturating_add(1);
            continue;
        }
        let source_key = format!("MSI\\{product_code}");
        let Some(name) = read_property(&product_code, "ProductName") else {
            outcome.degradations.push(RegistryDegradation {
                target: source_key.clone(),
                code: SCAN_SOURCE_DEGRADED.stable,
                message: "MSI 产品名不可读，已跳过该条".to_string(),
            });
            index = index.saturating_add(1);
            continue;
        };
        let rec = RawAppRecord {
            source: Some(AppSource::new(AppSourceKind::MsiProduct, source_key, false)),
            display_name: name,
            publisher: read_property(&product_code, "Publisher").unwrap_or_default(),
            display_version: read_property(&product_code, "ProductVersion").unwrap_or_default(),
            install_location: read_property(&product_code, "InstallLocation").unwrap_or_default(),
            uninstall_command: String::new(),
            quiet_uninstall_command: String::new(),
            modify_command: String::new(),
            product_code: product_code.clone(),
            install_date: String::new(),
            estimated_size_kb: None,
            system_component: false,
            no_remove: false,
            no_modify: false,
            hidden: false,
            url_info_about: String::new(),
            url_update_info: String::new(),
            url_help: String::new(),
            architecture: AppArch::Neutral,
            is_appx: false,
        };
        outcome.records.push(rec);
        index = index.saturating_add(1);
    }
    outcome
}

/// 读取单个 MSI 产品属性；失败返回 `None`。
fn read_property(product_code: &str, property: &str) -> Option<String> {
    let mut buf = [0u16; 512];
    let mut len = u32::try_from(buf.len()).unwrap_or(512);
    let code = to_wide(product_code);
    let prop = to_wide(property);
    // SAFETY: code/prop 为 NUL 结尾 UTF-16；buf 可写且 len 为其字符容量
    let status = unsafe {
        MsiGetProductInfoW(
            PWSTR::from_raw(code.as_ptr().cast_mut()),
            PWSTR::from_raw(prop.as_ptr().cast_mut()),
            Some(PWSTR::from_raw(buf.as_mut_ptr())),
            Some(&mut len),
        )
    };
    if status == ERROR_MORE_DATA {
        let needed = usize::try_from(len).unwrap_or(0).saturating_add(1);
        if needed > 32_768 {
            return None;
        }
        let mut big = vec![0u16; needed];
        let mut big_len = u32::try_from(needed).unwrap_or(0);
        // SAFETY: big 容量为 needed 个字符，big_len 与实际容量一致
        let retry = unsafe {
            MsiGetProductInfoW(
                PWSTR::from_raw(code.as_ptr().cast_mut()),
                PWSTR::from_raw(prop.as_ptr().cast_mut()),
                Some(PWSTR::from_raw(big.as_mut_ptr())),
                Some(&mut big_len),
            )
        };
        if retry == ERROR_SUCCESS {
            let text = from_wide_buf(&big);
            return if text.is_empty() { None } else { Some(text) };
        }
        return None;
    }
    if status != ERROR_SUCCESS {
        return None;
    }
    let text = from_wide_buf(&buf);
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}
