// crates/uninstaller-app/src/ui/format.rs v0.1.1
//! 列表与详情的展示格式化（`docs/UI-UX-SPEC.md` §2「列表列规范」、§8.4「本地化格式」）。
//!
//! 纯函数、无 I/O：大小加 `≈` 估算前缀、不可用一律 `—`；日期固定 `YYYY-MM-DD`。

use uninstaller_core::types::app::InstalledApp;
use uninstaller_core::types::group::AppGroup;

/// 缺失值占位符（全表统一，取自词条表）。
pub const UNKNOWN: &str = "—";
/// Traced 列实心标记。
pub const TRACED_MARK: &str = "●";
/// Traced 列无数据标记。
pub const UNTRACED_MARK: &str = "·";

/// 人类可读大小；`size_is_estimated` 时加 `≈` 前缀，不可用时为 [`UNKNOWN`]。
#[must_use]
pub fn size_text(app: &InstalledApp) -> String {
    match app.size_bytes {
        Some(bytes) => {
            let text = human_size(bytes);
            if app.size_is_estimated {
                format!("\u{2248}{text}")
            } else {
                text
            }
        }
        None => UNKNOWN.to_string(),
    }
}

/// 字节数转 `B/KB/MB/GB/TB`，两位有效数字以内。
#[must_use]
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        return format!("{bytes} B");
    }
    // 三位以上整数省略小数（`256 MB`），否则保留一位（`12.4 GB`），见 §2 列规范示例。
    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Unix 秒 → `YYYY-MM-DD`（UTC）；`None` 为 [`UNKNOWN`]。
#[must_use]
pub fn date_text(ts: Option<i64>) -> String {
    ts.map_or_else(
        || UNKNOWN.to_string(),
        |seconds| {
            let days = seconds.div_euclid(86_400);
            let (year, month, day) = civil_from_days(days);
            format!("{year:04}-{month:02}-{day:02}")
        },
    )
}

/// 详情面板「版本」字段：`display_version` 缺失时 `—`。
#[must_use]
pub fn version_text(app: &InstalledApp) -> String {
    app.display_version
        .as_deref()
        .unwrap_or(UNKNOWN)
        .to_string()
}

/// Traced 列标记（有追踪数据为实心标记）。
#[must_use]
pub fn traced_text(app: &InstalledApp) -> &'static str {
    if app.traced {
        TRACED_MARK
    } else {
        UNTRACED_MARK
    }
}

/// 分组中文/英文短标签（`group-switcher` 与详情面板共用）。
#[must_use]
pub fn group_label(group: AppGroup) -> &'static str {
    match group {
        AppGroup::Apps => crate::i18n::t(crate::i18n::keys::LABEL_GROUP_APPS),
        AppGroup::System => crate::i18n::t(crate::i18n::keys::LABEL_GROUP_SYSTEM),
        AppGroup::Hidden => crate::i18n::t(crate::i18n::keys::LABEL_GROUP_HIDDEN),
        AppGroup::Store => crate::i18n::t(crate::i18n::keys::LABEL_GROUP_STORE),
    }
}

/// Unix 天数 → 公历年月日（Howard Hinnant 的 `civil_from_days`）。
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_size_uses_two_significant_digits() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(999), "999 B");
        assert_eq!(human_size(1024), "1.0 KB");
        assert_eq!(human_size(256 * 1024 * 1024), "256 MB");
        assert_eq!(human_size(12_400_000_000), "11.5 GB");
    }

    #[test]
    fn date_text_matches_ui_spec_format() {
        assert_eq!(date_text(None), UNKNOWN);
        // 2026-12-31 00:00:00 UTC
        assert_eq!(date_text(Some(1_798_675_200)), "2026-12-31");
        // 闰日 2024-02-29
        assert_eq!(date_text(Some(1_709_164_800)), "2024-02-29");
    }

    #[test]
    fn group_labels_follow_spec() {
        assert_eq!(group_label(AppGroup::Store), "Microsoft Store Apps");
        assert_eq!(group_label(AppGroup::Hidden), "Hidden");
    }
}
