// crates/uninstaller-core/src/scan/tests_cache.rs v0.1.0
//! 缓存有效期判据（TC-DB-009）：`scanned_at` 超 7 天或时钟回拨时的丢弃口径。

#![allow(clippy::unwrap_used)]

use crate::provider::records::StoreScanOutcome;
use crate::types::app::InstalledApp;

use super::tests::record;
use super::{cache_is_fresh, cache_is_usable, ScanConfig, ScanPipeline, CACHE_TTL_SECONDS};

fn one_app(scanned_at: i64) -> InstalledApp {
    let rec = record(
        "Cached App",
        "Contoso",
        crate::types::group::AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{TTL}",
    );
    let result = ScanPipeline::new(ScanConfig {
        now: scanned_at * 1000,
        ..ScanConfig::default()
    })
    .stage_a(std::slice::from_ref(&rec), &StoreScanOutcome::default());
    result.apps.into_iter().next().unwrap()
}

#[test]
fn ttl_boundary_is_seven_days_inclusive() {
    let now = 1_800_000_000_i64;
    assert!(
        cache_is_fresh(now - CACHE_TTL_SECONDS, now),
        "刚好 7 天仍可用"
    );
    assert!(
        !cache_is_fresh(now - CACHE_TTL_SECONDS - 1, now),
        "超过 1 秒即过期"
    );
    assert!(
        cache_is_fresh(now + 60, now),
        "时钟回拨（未来时间戳）不判过期"
    );
}

#[test]
fn usable_requires_non_empty_and_fresh() {
    let now = 1_800_000_000_i64;
    assert!(!cache_is_usable(&[], now), "空缓存不可用");
    let fresh = one_app(now - 3_600);
    assert!(
        cache_is_usable(std::slice::from_ref(&fresh), now),
        "1 小时前可用"
    );
    let stale = one_app(now - CACHE_TTL_SECONDS - 86_400);
    assert!(
        !cache_is_usable(std::slice::from_ref(&stale), now),
        "8 天前不可用"
    );
}
