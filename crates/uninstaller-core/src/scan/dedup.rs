// crates/uninstaller-core/src/scan/dedup.rs v0.1.0
//! 去重合并与来源标签聚合（docs/DATA-MODEL.md §3.1、PRD FR-01 规则 3、AC-01-2）。
//!
//! 复用 `search::dedup::DedupKey` 的冻结哈希算法；来源键不参与去重，
//! 但以 `(kind, source_key)` 去重后作为多值属性保留在 `sources`/`source_keys`。

use std::collections::HashMap;

use crate::provider::records::RawAppRecord;
use crate::search::dedup::DedupKey;
use crate::types::app::InstalledApp;
use crate::types::group::AppGroup;

use super::convert::{dedup_key_of, to_installed_app};
use super::dedup_merge::{append_sources, fill_missing, sort_apps, source_priority};
use super::group::{classify_group, GroupInput};
use super::isolate::isolate;
use super::{ScanConfig, ScanDegradation};

/// 原始记录列表 → 去重后的 `InstalledApp`（保持首次出现顺序，组内按名称升序）。
#[must_use]
pub fn merge_records(records: &[RawAppRecord], config: &ScanConfig) -> Vec<InstalledApp> {
    merge_records_isolated(records, config).0
}

/// 同 [`merge_records`]，但单条记录转换 panic 时记降级并跳过该条（TC-DB-007）。
#[must_use]
pub fn merge_records_isolated(
    records: &[RawAppRecord],
    config: &ScanConfig,
) -> (Vec<InstalledApp>, Vec<ScanDegradation>) {
    let mut order: Vec<DedupKey> = Vec::new();
    let mut merged: HashMap<DedupKey, InstalledApp> = HashMap::new();
    let mut degradations: Vec<ScanDegradation> = Vec::new();
    for rec in records {
        let app = match isolate(|| to_installed_app(rec, config)) {
            Ok(app) => app,
            Err(message) => {
                let target = rec
                    .source
                    .as_ref()
                    .map(|s| s.source_key.clone())
                    .unwrap_or_else(|| rec.display_name.clone());
                degradations.push(super::isolate::degradation(&target, &message));
                continue;
            }
        };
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
    (apps, degradations)
}

/// 合并已缓存的 `InstalledApp` 与新增原始记录（阶段 B 补充来源）。
#[must_use]
pub fn merge_installed_with_records(
    existing: &[InstalledApp],
    extra: &[RawAppRecord],
    config: &ScanConfig,
) -> Vec<InstalledApp> {
    merge_installed_with_records_isolated(existing, extra, config).0
}

/// 同 [`merge_installed_with_records`]，并回传单条隔离产生的降级记录（TC-DB-007）。
#[must_use]
pub fn merge_installed_with_records_isolated(
    existing: &[InstalledApp],
    extra: &[RawAppRecord],
    config: &ScanConfig,
) -> (Vec<InstalledApp>, Vec<ScanDegradation>) {
    let mut apps = existing.to_vec();
    let (extra_apps, degradations) = merge_records_isolated(extra, config);
    for incoming in extra_apps {
        let key = dedup_key_of(&incoming);
        if let Some(current) = apps.iter_mut().find(|a| dedup_key_of(a) == key) {
            merge_into(current, incoming);
        } else {
            apps.push(incoming);
        }
    }
    sort_apps(&mut apps);
    (apps, degradations)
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
