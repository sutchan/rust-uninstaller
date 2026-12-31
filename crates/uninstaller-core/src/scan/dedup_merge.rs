// crates/uninstaller-core/src/scan/dedup_merge.rs v0.1.0
//! 去重合并细则：来源优先级、字段补齐、来源标签追加与稳定排序（§3.1 第 4 条）。

use std::collections::HashSet;

use crate::types::app::InstalledApp;
use crate::types::group::{AppGroup, AppSource, AppSourceKind};

/// 来源优先级（数值越大越优先作为主记录）。
///
/// 取该应用**全部来源中最高的优先级**（而非只看首条来源），
/// 使合并后的记录不因来源追加顺序而改变主记录选择结果。
#[must_use]
pub fn source_priority(app: &InstalledApp) -> u8 {
    app.sources
        .iter()
        .map(|s| priority_of_kind(s.kind))
        .max()
        .unwrap_or_else(|| priority_of_kind(AppSourceKind::Manual))
}

/// 单个来源类型的优先级权值（MSI 最高、手工最低）。
fn priority_of_kind(kind: AppSourceKind) -> u8 {
    match kind {
        AppSourceKind::MsiProduct | AppSourceKind::MsiInstallProperties => 5,
        AppSourceKind::RegistryUninstall64 => 4,
        AppSourceKind::RegistryUninstall32 => 3,
        AppSourceKind::AppxPackage => 2,
        AppSourceKind::Manual => 1,
    }
}

/// 仅补齐主记录中为空的字段，不覆盖已有非空值。
pub fn fill_missing(primary: &mut InstalledApp, sec: &InstalledApp) {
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
pub fn append_sources(primary: &mut InstalledApp, incoming: &[AppSource]) {
    let mut seen: HashSet<(AppSourceKind, String)> = primary
        .sources
        .iter()
        .map(|s| (s.kind, s.source_key.clone()))
        .collect();
    for src in incoming {
        if seen.insert((src.kind, src.source_key.clone())) {
            primary.sources.push(src.clone());
        }
    }
    primary.source_keys = primary
        .sources
        .iter()
        .map(|s| s.source_key.clone())
        .collect();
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
