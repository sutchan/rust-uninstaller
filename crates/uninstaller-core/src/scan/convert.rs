// crates/uninstaller-core/src/scan/convert.rs v0.1.0
//! `RawAppRecord` → `InstalledApp` 字段级转换（docs/DATA-MODEL.md §2.2/§2.3/§3.1）。
//!
//! 计算 `DedupKey`（复用 `search::dedup` 冻结的哈希算法）、解析安装日期、
//! 脱敏卸载命令摘要与大小单位换算；不做任何 I/O。

use crate::provider::records::RawAppRecord;
use crate::scan::{ScanConfig, ScanPipeline};
use crate::search::dedup::{DedupAnchor, DedupKey};
use crate::search::normalize::{normalize_name, normalize_path_for_compare};
use crate::types::app::{InstalledApp, SizeUnavailable};
use crate::types::group::{AppSource, AppSourceKind};

use super::group::{classify_group, GroupInput};

/// 由原始记录构造 `InstalledApp`（尚未聚合来源）。
#[must_use]
pub fn to_installed_app(rec: &RawAppRecord, config: &ScanConfig) -> InstalledApp {
    let display_name_norm = normalize_name(&rec.display_name);
    let publisher = non_empty(&rec.publisher);
    let publisher_norm = publisher.as_deref().map(normalize_name);
    let install_location = non_empty(&rec.install_location).map(|s| normalize_path_for_compare(&s));
    let product_code = non_empty(&rec.product_code);
    let install_date = parse_install_date(&rec.install_date);
    let now_sec = config.now / 1000;
    let recent_install = install_date.is_some_and(|d| {
        let limit = i64::from(config.recent_install_days).saturating_mul(86_400);
        now_sec > 0 && now_sec.saturating_sub(d) <= limit
    });
    let size_bytes = rec.estimated_size_kb.map(|kb| kb.saturating_mul(1024));
    let size_unavailable_reason = if size_bytes.is_none() {
        Some(if rec.source.as_ref().is_some_and(|s| s.limited_access) {
            SizeUnavailable::AccessDenied
        } else {
            SizeUnavailable::PathMissing
        })
    } else {
        None
    };
    let uninstall_command = non_empty(&rec.uninstall_command);
    let quiet_uninstall_command = non_empty(&rec.quiet_uninstall_command);
    let key = DedupKey::new(
        &rec.display_name,
        publisher.as_deref(),
        DedupAnchor::select(product_code.as_deref(), install_location.as_deref()),
    );
    let group_input = GroupInput {
        is_appx: rec.is_appx,
        system_component: rec.system_component,
        no_remove: rec.no_remove,
        no_modify: rec.no_modify,
        has_uninstall_command: uninstall_command.is_some(),
        display_name: &rec.display_name,
        publisher: &rec.publisher,
        parent_key_name: "",
        release_type: "",
    };
    let group = classify_group(&group_input);
    let source = source_from_record(rec);
    let registry_key_path = source.source_key.clone();
    let source_keys = vec![source.source_key.clone()];
    let uninstall_command_sanitized = uninstall_command
        .as_deref()
        .or(quiet_uninstall_command.as_deref())
        .and_then(sanitize_command);
    let forced_only = uninstall_command.is_none()
        && quiet_uninstall_command.is_none()
        && product_code.is_none()
        && !rec.is_appx;

    InstalledApp {
        id: key.app_id(),
        group,
        display_name: rec.display_name.clone(),
        display_name_norm,
        display_version: non_empty(&rec.display_version),
        publisher,
        publisher_norm,
        install_date,
        update_date: None,
        size_bytes,
        size_is_estimated: false,
        size_unavailable_reason,
        install_location,
        uninstall_command,
        quiet_uninstall_command,
        uninstall_command_sanitized,
        modify_command: non_empty(&rec.modify_command),
        product_code,
        icon_cache_key: None,
        has_icon: false,
        system_component: rec.system_component,
        no_remove: rec.no_remove,
        no_modify: rec.no_modify,
        hidden: group == crate::types::group::AppGroup::Hidden,
        traced: false,
        recent_install,
        forced_only,
        limited_access: rec.source.as_ref().is_some_and(|s| s.limited_access),
        registry_key_path: Some(registry_key_path),
        install_location_exists: size_bytes.is_some(),
        homepage_url: non_empty(&rec.url_info_about),
        help_url: non_empty(&rec.url_update_info).or_else(|| non_empty(&rec.url_help)),
        sources: vec![source],
        source_keys,
        is_appx: rec.is_appx,
        architecture: architecture_of(rec),
        scanned_at: now_sec,
    }
}

/// 构造来源标签；缺失时由扫描器按视图补齐，避免契约断言失败。
#[must_use]
pub fn source_from_record(rec: &RawAppRecord) -> AppSource {
    rec.source.clone().unwrap_or_else(|| {
        AppSource::new(default_kind(rec), format!("HKLM\\Uninstall\\{}", rec.display_name), false)
    })
}

/// 由记录标志推断默认来源类型。
#[must_use]
pub fn default_kind(rec: &RawAppRecord) -> AppSourceKind {
    if rec.is_appx {
        AppSourceKind::AppxPackage
    } else if !rec.product_code.is_empty() {
        AppSourceKind::MsiProduct
    } else {
        AppSourceKind::RegistryUninstall64
    }
}

/// 解析 `InstallDate`（`YYYYMMDD`）为 UTC Unix 秒；非法值返回 `None`。
#[must_use]
pub fn parse_install_date(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year = i32::from(s[0..4].parse::<u16>().ok()?);
    let month = u32::from(s[4..6].parse::<u8>().ok()?);
    let day = u32::from(s[6..8].parse::<u8>().ok()?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let days_from_civil = days_from_civil(year, month, day)?;
    Some(days_from_civil.saturating_mul(86_400))
}

/// Howard Hinnant 的公历日数算法（UTC，无外部依赖）。
fn days_from_civil(year: i32, month: u32, day: u32) -> Option<i64> {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = i64::from(month);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// 仅保留可执行文件名与 MSI GUID 参数，避免泄漏完整命令行。
#[must_use]
pub fn sanitize_command(cmd: &str) -> Option<String> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    let exe = trimmed
        .split_once(" /x ")
        .map_or(trimmed, |(head, _)| head.trim());
    let exe = exe.trim_start_matches('"').trim();
    let name = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
    let name = name.split_whitespace().next().unwrap_or("uninstaller");
    if trimmed.contains(" /x ") {
        let guid = trimmed
            .split_once(" /x ")
            .map(|(_, tail)| tail.trim().split_whitespace().next().unwrap_or(""))
            .unwrap_or("");
        if !guid.is_empty() {
            return Some(format!("{name} /x {guid}"));
        }
    }
    Some(name.to_string())
}

/// 空串归一化为 `None`。
#[must_use]
pub fn non_empty(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// 记录架构（视图推断，非精确 PE 解析）。
fn architecture_of(rec: &RawAppRecord) -> Option<crate::types::app::AppArch> {
    use crate::types::app::AppArch;
    match rec.source.as_ref().map(|s| s.kind) {
        Some(crate::types::group::AppSourceKind::RegistryUninstall32) => Some(AppArch::X86),
        Some(crate::types::group::AppSourceKind::RegistryUninstall64) => Some(AppArch::X64),
        Some(crate::types::group::AppSourceKind::AppxPackage) => Some(AppArch::Neutral),
        _ => None,
    }
}

/// 由 `InstalledApp` 还原 `DedupKey`（增量合并使用，哈希算法不变）。
#[must_use]
pub fn dedup_key_of(app: &InstalledApp) -> DedupKey {
    DedupKey::new(
        &app.display_name,
        app.publisher.as_deref(),
        DedupAnchor::select(app.product_code.as_deref(), app.install_location.as_deref()),
    )
}

/// 当前扫描时刻（秒），供同批记录共用。
#[must_use]
pub fn now_seconds(config: &ScanConfig) -> i64 {
    ScanPipeline::now_seconds(config)
}
