// crates/uninstaller-core/src/provider/tests_contract.rs v0.1.0
//! L2 契约断言在 core 侧的自检（同一套断言亦供 platform 的 `WindowsProvider` 调用）。

#![allow(clippy::unwrap_used)]

use std::collections::HashMap;
use std::path::PathBuf;

use crate::provider::contract_tests::{
    assert_app_source_contract, assert_group_contract, assert_icon_data_contract,
    assert_icon_provider_contract, assert_platform_contract,
};
use crate::provider::fake::FakePlatformProvider;
use crate::provider::records::{IconData, PlatformCapabilities, RawAppRecord, SystemPaths};
use crate::provider::{AppSourceProvider, IconProvider};
use crate::search::dedup::icon_cache_key;
use crate::types::group::{AppGroup, AppSource, AppSourceKind};

fn fixture(kind: AppSourceKind, key: &str) -> RawAppRecord {
    RawAppRecord {
        source: Some(AppSource::new(kind, key, false)),
        display_name: "Contract Sample".to_string(),
        publisher: "Contoso".to_string(),
        display_version: "1.0".to_string(),
        install_location: String::new(),
        uninstall_command: String::new(),
        quiet_uninstall_command: String::new(),
        modify_command: String::new(),
        product_code: String::new(),
        install_date: String::new(),
        estimated_size_kb: None,
        system_component: false,
        no_remove: false,
        no_modify: false,
        hidden: false,
        url_info_about: String::new(),
        url_update_info: String::new(),
        url_help: String::new(),
        architecture: crate::types::app::AppArch::X64,
        is_appx: false,
    }
}

#[test]
fn fake_provider_satisfies_full_l2_source_icon_and_platform_contracts() {
    let mut fake = FakePlatformProvider {
        capabilities: PlatformCapabilities {
            registry_uninstall: true,
            ..PlatformCapabilities::default()
        },
        paths: SystemPaths {
            windows_dir: PathBuf::from(r"C:\Windows"),
            system_drive: PathBuf::from(r"C:\"),
            ..SystemPaths::default()
        },
        now: 1_700_000_000_000,
        registry_records: vec![
            fixture(
                AppSourceKind::RegistryUninstall64,
                r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{A}",
            ),
            fixture(
                AppSourceKind::RegistryUninstall32,
                r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{A}",
            ),
        ],
        cache_dir: PathBuf::from(r"C:\ProgramData\rust-uninstaller\icons"),
        ..FakePlatformProvider::default()
    };
    let mut msi = fixture(
        AppSourceKind::MsiProduct,
        "{11111111-1111-4111-8111-111111111111}",
    );
    msi.product_code = "{11111111-1111-4111-8111-111111111111}".to_string();
    fake.msi_records = vec![msi];
    fake.store_outcome.unsupported = true;

    let icon = IconData {
        cache_key: icon_cache_key("exe", r"C:\app.exe", 0, 32),
        width: 2,
        height: 2,
        rgba: vec![255; 16],
    };
    fake.icons = HashMap::from([(r"C:\app.exe".to_string(), icon.clone())]);

    assert_app_source_contract(&fake as &dyn AppSourceProvider, true);
    assert_icon_provider_contract(&fake as &dyn IconProvider);
    assert_icon_data_contract(&icon);
    assert_platform_contract(&fake as &dyn crate::provider::PlatformProvider, true);
    assert_group_contract(AppGroup::Apps, false);
    assert_group_contract(AppGroup::Store, true);
}
