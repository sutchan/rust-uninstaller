// crates/uninstaller-app/src/test_fixture.rs v0.1.1
//! 界面用例的条目夹具（仅测试编译）。
//!
//! core 侧的 `search::testkit` 是 `pub(crate)`，app crate 无法复用，故在此独立构造；
//! 字段取值固定，便于断言文本（`256 MB` / `2026-12-01` / 估算标记）。

use uninstaller_core::search::normalize_name;
use uninstaller_core::types::app::InstalledApp;
use uninstaller_core::types::group::{AppGroup, AppSource, AppSourceKind};

/// 构造一条最小可用条目。
pub fn app(id: &str, name: &str, group: AppGroup) -> InstalledApp {
    let registry_key = format!(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{id}");
    InstalledApp {
        id: id.to_string(),
        group,
        display_name: name.to_string(),
        display_name_norm: normalize_name(name),
        display_version: Some("1.2.3".to_string()),
        publisher: Some("Example Corp".to_string()),
        publisher_norm: Some(normalize_name("Example Corp")),
        install_date: Some(1_798_675_200), // 2026-12-31 UTC
        update_date: None,
        size_bytes: Some(256 * 1024 * 1024),
        size_is_estimated: false,
        size_unavailable_reason: None,
        install_location: Some(r"C:\Program Files\Example Studio".to_string()),
        uninstall_command: None,
        quiet_uninstall_command: None,
        uninstall_command_sanitized: Some(
            r#""C:\Program Files\Example\uninst.exe" /S"#.to_string(),
        ),
        modify_command: None,
        product_code: None,
        icon_cache_key: None,
        has_icon: false,
        system_component: false,
        no_remove: false,
        no_modify: false,
        hidden: false,
        traced: false,
        recent_install: false,
        forced_only: false,
        limited_access: false,
        registry_key_path: Some(registry_key.clone()),
        install_location_exists: true,
        homepage_url: None,
        help_url: None,
        sources: vec![AppSource::new(
            AppSourceKind::RegistryUninstall64,
            id,
            false,
        )],
        source_keys: vec![registry_key],
        is_appx: group == AppGroup::Store,
        architecture: None,
        scanned_at: 0,
    }
}

/// 三条覆盖核心展示分支的夹具：普通项、估算大小项、Store 组项。
pub fn sample_apps() -> Vec<InstalledApp> {
    let mut studio = app("a1", "Example Studio 2026", AppGroup::Apps);
    studio.traced = true;
    studio.recent_install = true;

    let mut notes = app("a2", "Contoso Notes", AppGroup::Apps);
    notes.size_bytes = Some(12 * 1024 * 1024);
    notes.size_is_estimated = true;
    notes.install_date = None;

    let store = app("a3", "Store Photos", AppGroup::Store);
    vec![studio, notes, store]
}

/// 压测夹具：`count` 条名称带序号的条目（搜索性能用例）。
pub fn many_apps(count: usize) -> Vec<InstalledApp> {
    (0..count)
        .map(|index| {
            let name = format!("App {index:04} Tool");
            app(&format!("id-{index}"), &name, AppGroup::Apps)
        })
        .collect()
}
