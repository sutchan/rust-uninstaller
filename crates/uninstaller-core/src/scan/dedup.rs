// crates/uninstaller-core/src/scan/dedup.rs v0.1.0
//! 去重合并与来源标签聚合（docs/DATA-MODEL.md §3.1、PRD FR-01 规则 3、AC-01-2）。
//!
//! 复用 `search::dedup::DedupKey` 的冻结哈希算法；来源键不参与去重，
//! 但以 `(kind, source_key)` 去重后作为多值属性保留在 `sources`/`source_keys`。

use std::collections::{HashMap, HashSet};

use crate::provider::records::RawAppRecord;
use crate::search::dedup::DedupKey;
use crate::types::app::InstalledApp;
use crate::types::group::AppGroup;

use super::convert::{dedup_key_of, to_installed_app};
use super::group::{classify_group, GroupInput};
use super::ScanConfig;

/// 来源优先级（§3.1 第 4 条）：数值越大越优先作为主记录。
fn source_priority(app: &InstalledApp) -> u8 {
    use crate::types::group::AppSourceKind;
    let kind = app
        .sources
        .first()
        .map_or(AppSourceKind::Manual, |s| s.kind);
    match kind {
        AppSourceKind::MsiProduct | AppSourceKind::MsiInstallProperties => 5,
        AppSourceKind::RegistryUninstall64 => 4,
        AppSourceKind::RegistryUninstall32 => 3,
        AppSourceKind::AppxPackage => 2,
        AppSourceKind::Manual => 1,
    }
}

/// 原始记录列表 → 去重后的 `InstalledApp`（保持首次出现顺序，组内按名称升序）。
#[must_use]
pub fn merge_records(records: &[RawAppRecord], config: &ScanConfig) -> Vec<InstalledApp> {
    let mut order: Vec<DedupKey> = Vec::new();
    let mut merged: HashMap<DedupKey, InstalledApp> = HashMap::new();
    for rec in records {
        let app = to_installed_app(rec, config);
        if app.display_name_norm.is_empty() {
            continue;
        }
        let key = dedup_key_of(&app);
        if let Some(existing) = merged.get_mut(&key) {
            merge_into(existing, app);
        } else {
            order.push(key.clone());
            merged.insert(key, app);
        }
    }
    let mut apps: Vec<InstalledApp> = order
        .into_iter()
        .filter_map(|key| merged.remove(&key))
        .collect();
    sort_apps(&mut apps);
    apps
}

/// 合并已缓存的 `InstalledApp` 与新增原始记录（阶段 B 补充来源）。
#[must_use]
pub fn merge_installed_with_records(
    existing: &[InstalledApp],
    extra: &[RawAppRecord],
    config: &ScanConfig,
) -> Vec<InstalledApp> {
    let mut apps = existing.to_vec();
    let extra_apps = merge_records(extra, config);
    for incoming in extra_apps {
        let key = dedup_key_of(&incoming);
        if let Some(current) = apps.iter_mut().find(|a| dedup_key_of(a) == key) {
            merge_into(current, incoming);
        } else {
            apps.push(incoming);
        }
    }
    sort_apps(&mut apps);
    apps
}

/// 主记录字段为空时从副记录补齐；来源标签追加去重；标志位取逻辑或。
fn merge_into(primary: &mut InstalledApp, secondary: InstalledApp) {
    let sec_sources = secondary.sources.clone();
    let flags = (
        secondary.limited_access,
        secondary.system_component,
        secondary.no_remove,
        secondary.no_modify,
        secondary.hidden,
        secondary.is_appx,
        secondary.traced,
        secondary.install_location_exists,
        secondary.has_icon,
        secondary.recent_install,
    );
    // 高优先级来源成为主记录（保留 id 与已聚合的来源列表）
    if source_priority(&secondary) > source_priority(primary) {
        let old_id = primary.id.clone();
        let old_sources = std::mem::take(&mut primary.sources);
        let old_keys = std::mem::take(&mut primary.source_keys);
        *primary = secondary;
        primary.id = old_id;
        primary.sources = old_sources;
        primary.source_keys = old_keys;
    } else {
        fill_missing(primary, &secondary);
    }
    append_sources(primary, &sec_sources);
    primary.limited_access |= flags.0;
    primary.system_component |= flags.1;
    primary.no_remove |= flags.2;
    primary.no_modify |= flags.3;
    primary.hidden |= flags.4;
    primary.is_appx |= flags.5;
    primary.traced |= flags.6;
    primary.install_location_exists |= flags.7;
    primary.has_icon |= flags.8;
    primary.recent_install |= flags.9;
    // 分组取合并后结论（§3.1 第 7 条）
    let group = classify_group(&GroupInput {
        is_appx: primary.is_appx,
        system_component: primary.system_component,
        no_remove: primary.no_remove,
        no_modify: primary.no_modify,
        has_uninstall_command: primary.uninstall_command.is_some(),
        display_name: &primary.display_name,
        publisher: primary.publisher.as_deref().unwrap_or(""),
        parent_key_name: "",
        release_type: "",
    });
    primary.group = group;
    primary.hidden = group == AppGroup::Hidden;
    primary.forced_only = primary.uninstall_command.is_none()
        && primary.quiet_uninstall_command.is_none()
        && primary.product_code.is_none()
        && !primary.is_appx;
}

/// 仅补齐主记录中为空的字段，不覆盖已有非空值。
fn fill_missing(primary: &mut InstalledApp, sec: &InstalledApp) {
    if primary.display_version.is_none() {
        primary.display_version = sec.display_version.clone();
    }
    if primary.publisher.is_none() {
        primary.publisher = sec.publisher.clone();
        primary.publisher_norm = sec.publisher_norm.clone();
    }
    if primary.install_date.is_none() {
        primary.install_date = sec.install_date;
    }
    if primary.update_date.is_none() {
        primary.update_date = sec.update_date;
    }
    if primary.size_bytes.is_none() {
        primary.size_bytes = sec.size_bytes;
        primary.size_is_estimated = sec.size_is_estimated;
        primary.size_unavailable_reason = sec.size_unavailable_reason;
    }
    if primary.install_location.is_none() {
        primary.install_location = sec.install_location.clone();
    }
    if primary.uninstall_command.is_none() {
        primary.uninstall_command = sec.uninstall_command.clone();
    }
    if primary.quiet_uninstall_command.is_none() {
        primary.quiet_uninstall_command = sec.quiet_uninstall_command.clone();
    }
    if primary.uninstall_command_sanitized.is_none() {
        primary.uninstall_command_sanitized = sec.uninstall_command_sanitized.clone();
    }
    if primary.modify_command.is_none() {
        primary.modify_command = sec.modify_command.clone();
    }
    if primary.product_code.is_none() {
        primary.product_code = sec.product_code.clone();
    }
    if primary.homepage_url.is_none() {
        primary.homepage_url = sec.homepage_url.clone();
    }
    if primary.help_url.is_none() {
        primary.help_url = sec.help_url.clone();
    }
    if primary.architecture.is_none() {
        primary.architecture = sec.architecture;
    }
}

/// `(kind, source_key)` 相同只保留一条来源标签。
fn append_sources(primary: &mut InstalledApp, incoming: &[crate::types::group::AppSource]) {
    let mut seen: HashSet<(crate::types::group::AppSourceKind, String)> = primary
        .sources
        .iter()
        .map(|s| (s.kind, s.source_key.clone()))
        .collect();
    for src in incoming {
        if seen.insert((src.kind, src.source_key.clone())) {
            primary.sources.push(src.clone());
        }
    }
    primary.source_keys = primary.sources.iter().map(|s| s.source_key.clone()).collect();
}

/// 组内按名称升序，组间固定 Apps / System / Hidden / Store；相同键按 `id` 稳定排序。
pub(crate) fn sort_apps(apps: &mut [InstalledApp]) {
    let rank = |g: AppGroup| match g {
        AppGroup::Apps => 0u8,
        AppGroup::System => 1,
        AppGroup::Hidden => 2,
        AppGroup::Store => 3,
    };
    apps.sort_by(|a, b| {
        rank(a.group)
            .cmp(&rank(b.group))
            .then_with(|| a.display_name_norm.cmp(&b.display_name_norm))
            .then_with(|| a.id.cmp(&b.id))
    });
}
