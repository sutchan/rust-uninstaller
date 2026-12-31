// crates/uninstaller-core/src/scan/tests_group.rs v0.1.0
//! 分组判定、缓存预热、安装日期与 L2 契约断言自检。

#![allow(clippy::unwrap_used)]

use crate::provider::contract_tests::assert_app_source_contract;
use crate::provider::fake::FakePlatformProvider;
use crate::provider::records::StoreScanOutcome;
use crate::provider::AppSourceProvider;
use crate::types::group::{AppGroup, AppSourceKind};

use super::convert::parse_install_date;
use super::group::{classify_group, GroupInput};
use super::size::{within_budget, SizeBudget};
use super::tests::record;
use super::{source_fingerprint, ScanConfig, ScanPipeline};

#[test]
fn cache_warmup_detects_fingerprint_mismatch_and_reuses_matching_cache() {
    let rec = record(
        "Cached App",
        "Contoso",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{CACHE}",
    );
    let pipeline = ScanPipeline::new(ScanConfig::default());
    let base = pipeline.stage_a(std::slice::from_ref(&rec), &StoreScanOutcome::default());
    let fp = source_fingerprint(&base.apps);
    let hit = pipeline.stage_a_from_cache(&base.apps, &fp, &[]);
    assert_eq!(hit.apps.len(), 1);
    assert!(hit.degradations.is_empty());
    let mismatch = pipeline.stage_a_from_cache(&base.apps, "stale-fingerprint", &[rec]);
    assert_eq!(mismatch.apps.len(), 1);
    assert!(mismatch
        .degradations
        .iter()
        .any(|d| d.code.stable == "scan.source_degraded"));
}

#[test]
fn grouping_rules_and_recent_install_and_date_parse() {
    let input = GroupInput {
        is_appx: false,
        system_component: true,
        no_remove: false,
        no_modify: false,
        has_uninstall_command: false,
        display_name: "Hidden Item",
        publisher: "Contoso",
        parent_key_name: "",
        release_type: "Security Update",
    };
    assert_eq!(classify_group(&input), AppGroup::Hidden);
    assert_eq!(parse_install_date("20261231"), Some(1798675200));
    assert_eq!(parse_install_date("bad"), None);

    let mut rec = record(
        "Fresh App",
        "Contoso",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{FRESH}",
    );
    rec.install_date = "20261225".to_string();
    let config = ScanConfig {
        now: 1_799_000_000_000,
        recent_install_days: 30,
        estimate_sizes: false,
    };
    let result = ScanPipeline::new(config).stage_a(&[rec], &StoreScanOutcome::default());
    assert!(result.apps[0].recent_install);
    assert_eq!(result.apps[0].group, AppGroup::Apps);
    assert!(within_budget(&SizeBudget::default(), 8, 50_000, 2_000));
    assert!(!within_budget(&SizeBudget::default(), 9, 50_000, 2_000));
}

#[test]
fn fake_provider_passes_same_l2_contract_assertions() {
    let fake = FakePlatformProvider {
        registry_records: vec![record(
            "Contract App",
            "Contoso",
            AppSourceKind::RegistryUninstall64,
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{CONTRACT}",
        )],
        store_outcome: StoreScanOutcome {
            unsupported: true,
            ..StoreScanOutcome::default()
        },
        ..FakePlatformProvider::default()
    };
    assert_app_source_contract(&fake as &dyn AppSourceProvider, true);
}
