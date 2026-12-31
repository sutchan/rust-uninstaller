// crates/uninstaller-platform/src/appx/mod.rs v0.1.0
//! Store / Appx 包枚举（Q-04 裁决：维持仅 Store Apps；docs/ARCHITECTURE.md §6.1）。
//!
//! WinRT 调用前按 §6.1 初始化 MTA（或复用当前 STA）；Win7 等无 ActivationFactory
//! 的环境返回 `unsupported = true`，其它失败返回 `degraded = Some(原因)`，不返回假空列表。

use uninstaller_core::provider::records::{RawAppRecord, StoreScanOutcome};
use uninstaller_core::types::app::AppArch;
use uninstaller_core::types::group::{AppSource, AppSourceKind};
use windows::Management::Deployment::PackageManager;
use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
use windows_core::HRESULT;

/// `REGDB_E_CLASSNOTREG`：Win7 无 Appx ActivationFactory。
const REGDB_E_CLASSNOTREG: HRESULT = HRESULT(0x8004_0154u32 as _);

/// 扫描 Store 包；不可用/失败时如实携带降级原因。
#[must_use]
pub fn scan_store_packages() -> StoreScanOutcome {
    // SAFETY: RoInitialize 为 WinRT 线程初始化调用；成功后由本函数配对 RoUninitialize
    let init = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
    let owns_init = init.is_ok();
    if let Err(err) = init {
        // RPC_E_CHANGED_MODE 表示线程已初始化为 STA，可直接复用
        if err.code() != HRESULT(0x8001_0106u32 as _) {
            return StoreScanOutcome {
                records: Vec::new(),
                unsupported: false,
                degraded: Some(format!("WinRT MTA 初始化失败: {err}")),
            };
        }
    }
    let outcome = collect_packages();
    if owns_init {
        // SAFETY: 本函数成功调用了 RoInitialize，需配对调用 RoUninitialize
        unsafe { RoUninitialize() };
    }
    outcome
}

/// 激活 `PackageManager` 并枚举全部包（仅保留非框架包）。
fn collect_packages() -> StoreScanOutcome {
    let manager = match PackageManager::new() {
        Ok(m) => m,
        Err(err) => {
            return StoreScanOutcome {
                records: Vec::new(),
                unsupported: err.code() == REGDB_E_CLASSNOTREG,
                degraded: Some(format!("PackageManager 激活失败: {err}")),
            };
        }
    };
    let iterable = match manager.FindPackages() {
        Ok(it) => it,
        Err(err) => {
            return StoreScanOutcome {
                records: Vec::new(),
                unsupported: false,
                degraded: Some(format!("FindPackages 失败: {err}")),
            };
        }
    };
    let mut records = Vec::new();
    for package in iterable {
        if let Some(rec) = package_to_record(&package) {
            records.push(rec);
        }
    }
    StoreScanOutcome {
        records,
        unsupported: false,
        degraded: None,
    }
}

/// 把单个 `Package` 转为 `RawAppRecord`；框架/资源包跳过（返回 `None`）。
fn package_to_record(package: &windows::ApplicationModel::Package) -> Option<RawAppRecord> {
    // 框架包不作为用户可卸载应用展示
    if package.IsFramework().ok()? {
        return None;
    }
    let id = package.Id().ok()?;
    let name = id.Name().ok()?.to_string_lossy();
    let full_name = id.FullName().ok()?.to_string_lossy();
    let family_name = id.FamilyName().ok()?.to_string_lossy();
    let publisher = id.Publisher().ok()?.to_string_lossy();
    let version = id.Version().ok();
    let display_version = version.map_or_else(String::new, |v| {
        format!("{}.{}.{}.{}", v.Major, v.Minor, v.Build, v.Revision)
    });
    if name.trim().is_empty() || full_name.trim().is_empty() {
        return None;
    }
    Some(RawAppRecord {
        source: Some(AppSource::new(
            AppSourceKind::AppxPackage,
            full_name.clone(),
            false,
        )),
        display_name: name,
        publisher,
        display_version,
        install_location: String::new(),
        uninstall_command: String::new(),
        quiet_uninstall_command: String::new(),
        modify_command: String::new(),
        product_code: family_name,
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
        is_appx: true,
    })
}
