// crates/uninstaller-core/src/search/testkit.rs v0.1.0
//! 搜索/排序/视图用例共用的条目夹具（仅测试编译）。

use crate::types::app::InstalledApp;
use crate::types::group::{AppGroup, AppSource, AppSourceKind};

use super::normalize::normalize_name;

/// 构造最小可用条目（其余字段取确定性缺省值）。
pub(crate) fn make_app(id: &str, name: &str, group: AppGroup) -> InstalledApp {
    InstalledApp {
        id: id.to_string(),
        group,
        display_name: name.to_string(),
        display_name_norm: normalize_name(name),
        display_version: None,
        publisher: None,
        publisher_norm: None,
        install_date: None,
        update_date: None,
        size_bytes: None,
        size_is_estimated: false,
        size_unavailable_reason: None,
        install_location: None,
        uninstall_command: None,
        quiet_uninstall_command: None,
        uninstall_command_sanitized: None,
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
        registry_key_path: None,
        install_location_exists: false,
        homepage_url: None,
        help_url: None,
        sources: vec![AppSource::new(
            AppSourceKind::RegistryUninstall64,
            id,
            false,
        )],
        source_keys: vec![id.to_string()],
        is_appx: group == AppGroup::Store,
        architecture: None,
        scanned_at: 0,
    }
}

/// 设置发布者（同时写入归一化字段）。
pub(crate) fn set_publisher(app: &mut InstalledApp, publisher: &str) {
    app.publisher = Some(publisher.to_string());
    app.publisher_norm = Some(normalize_name(publisher));
}

/// 设置安装路径。
pub(crate) fn set_path(app: &mut InstalledApp, path: &str) {
    app.install_location = Some(path.to_string());
}

/// 设置大小（字节）。
pub(crate) fn set_size(app: &mut InstalledApp, size: u64) {
    app.size_bytes = Some(size);
    app.size_unavailable_reason = None;
}

/// 设置安装日期（UTC Unix 秒）。
pub(crate) fn set_install_date(app: &mut InstalledApp, ts: i64) {
    app.install_date = Some(ts);
}

/// 设置更新日期（UTC Unix 秒）。
pub(crate) fn set_update_date(app: &mut InstalledApp, ts: i64) {
    app.update_date = Some(ts);
}
