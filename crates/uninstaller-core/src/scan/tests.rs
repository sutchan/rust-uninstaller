// crates/uninstaller-core/src/scan/tests.rs v0.1.0
//! 扫描与去重核心单测（AC-01-2/4、分组、大小估算、来源指纹、缓存预热）。

#![allow(clippy::unwrap_used)]

use crate::provider::records::{RawAppRecord, StoreScanOutcome};
use crate::provider::fake::FakePlatformProvider;
use crate::provider::AppSourceProvider;
use crate::provider::contract_tests::assert_app_source_contract;
use crate::types::app::{AppArch, SizeUnavailable};
use crate::types::group::{AppGroup, AppSource, AppSourceKind};

use super::convert::parse_install_date;
use super::group::{classify_group, GroupInput};
use super::size::{within_budget, SizeBudget};
use super::{source_fingerprint, ScanConfig, ScanPipeline};

/// 构造一条注册表原始记录。
fn record(name: &str, publisher: &str, kind: AppSourceKind, key: &str) -> RawAppRecord {
    RawAppRecord {
        source: Some(AppSource::new(kind, key, false)),
        display_name: name.to_string(),
        publisher: publisher.to_string(),
        display_version: "1.0".to_string(),
        install_location: String::new(),
        uninstall_command: String::new(),
        quiet_uninstall_command: String::new(),
        modify_command: String::new(),
        product_code: String::new(),
        install_date: String::new(),
        estimated_size_kb: Some(1024),
        system_component: false,
        no_remove: false,
        no_modify: false,
        hidden: false,
        url_info_about: String::new(),
        url_update_info: String::new(),
        url_help: String::new(),
        architecture: if kind == AppSourceKind::RegistryUninstall32 {
            AppArch::X86
        } else {
            AppArch::X64
        },
        is_appx: false,
    }
}

#[test]
fn ac01_2_four_group_counts_sum_to_deduped_total_and_wow64_merges() {
    let hklm64 = record(
        "Example Studio 2026",
        "Example Corp",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{AAA}",
    );
    let wow32 = record(
        "Example Studio 2026",
        "Example Corp",
        AppSourceKind::RegistryUninstall32,
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\{AAA}",
    );
    let mut system = record(
        "Windows Update Helper",
        "Microsoft Corporation",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{SYS}",
    );
    system.system_component = true;
    system.uninstall_command = r"msiexec.exe /x {SYS}".to_string();
    let mut hidden = record(
        "Hidden Runtime",
        "Contoso",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{HID}",
    );
    hidden.system_component = true;
    hidden.no_modify = true;
    let mut store = record(
        "Contoso Notes",
        "Contoso",
        AppSourceKind::AppxPackage,
        "ContosoNotes_8wekyb3d8bbwe",
    );
    store.is_appx = true;
    store.product_code = "ContosoNotes_8wekyb3d8bbwe".to_string();

    let pipeline = ScanPipeline::new(ScanConfig::default());
    let result = pipeline.stage_a(
        &[hklm64, wow32, system, hidden],
        &StoreScanOutcome {
            records: vec![store],
            unsupported: false,
            degraded: None,
        },
    );
    assert_eq!(result.apps.len(), 4, "HKLM64 + Wow6432Node 同应用只保留 1 行");
    assert_eq!(result.groups.total(), result.apps.len());
    assert_eq!(result.groups.apps, 1);
    assert_eq!(result.groups.system, 1);
    assert_eq!(result.groups.hidden, 1);
    assert_eq!(result.groups.store, 1);
    assert_eq!(result.completion_rate_percent(), 100);

    let merged = result
        .apps
        .iter()
        .find(|a| a.display_name == "Example Studio 2026")
        .unwrap();
    assert_eq!(merged.sources.len(), 2, "来源标签数应等于实际来源键数");
    assert_eq!(merged.source_keys.len(), merged.sources.len());
    assert!(merged.sources.iter().any(|s| s.kind == AppSourceKind::RegistryUninstall64));
    assert!(merged.sources.iter().any(|s| s.kind == AppSourceKind::RegistryUninstall32));
}

#[test]
fn ac01_4_degraded_store_and_size_do_not_abort_scan() {
    let mut app = record(
        "Broken Path App",
        "Contoso",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{BROKEN}",
    );
    app.estimated_size_kb = None;
    let config = ScanConfig {
        estimate_sizes: true,
        ..ScanConfig::default()
    };
    let pipeline = ScanPipeline::new(config);
    let mut result = pipeline.stage_a(
        &[app],
        &StoreScanOutcome {
            records: Vec::new(),
            unsupported: true,
            degraded: None,
        },
    );
    result.apps[0].install_location = Some(r"d:\missing\path".to_string());
    pipeline.stage_b(
        &mut result,
        &[],
        &[],
        &super::RiskContext::default(),
        &|_| Err(SizeUnavailable::PathMissing),
    );
    assert_eq!(result.completion_rate_percent(), 100);
    assert_eq!(result.apps.len(), 1);
    assert!(result.apps[0].size_bytes.is_none());
    assert_eq!(result.apps[0].size_unavailable_reason, Some(SizeUnavailable::PathMissing));
    assert!(result.degradations.iter().any(|d| d.code.stable == "scan.store_unsupported"));
    assert!(result.degradations.iter().any(|d| d.code.stable == "scan.size_unavailable"));
}

#[test]
fn stage_b_estimates_size_and_marks_estimated_flag() {
    let mut rec = record(
        "Estimated App",
        "Contoso",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{EST}",
    );
    rec.estimated_size_kb = None;
    rec.install_location = r"c:\program files\estimated app".to_string();
    let pipeline = ScanPipeline::new(ScanConfig {
        estimate_sizes: true,
        ..ScanConfig::default()
    });
    let mut result = pipeline.stage_a(&[rec], &StoreScanOutcome::default());
    pipeline.stage_b(
        &mut result,
        &[],
        &[],
        &super::RiskContext::default(),
        &|path| Ok(if path.contains("estimated") { 4096 } else { 0 }),
    );
    assert_eq!(result.apps[0].size_bytes, Some(4096));
    assert!(result.apps[0].size_is_estimated);
    assert!(result.apps[0].size_unavailable_reason.is_none());
}

#[test]
fn cache_warmup_detects_fingerprint_mismatch_and_reuses_matching_cache() {
    let rec = record(
        "Cached App",
        "Contoso",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{CACHE}",
    );
    let pipeline = ScanPipeline::new(ScanConfig::default());
    let base = pipeline.stage_a(&[rec.clone()], &StoreScanOutcome::default());
    let fp = source_fingerprint(&base.apps);
    let hit = pipeline.stage_a_from_cache(&base.apps, &fp, &[]);
    assert_eq!(hit.apps.len(), 1);
    assert!(hit.degradations.is_empty());
    let mismatch = pipeline.stage_a_from_cache(&base.apps, "stale-fingerprint", &[rec]);
    assert_eq!(mismatch.apps.len(), 1);
    assert!(mismatch.degradations.iter().any(|d| d.code.stable == "scan.source_degraded"));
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
    let mut fake = FakePlatformProvider::default();
    fake.registry_records = vec![record(
        "Contract App",
        "Contoso",
        AppSourceKind::RegistryUninstall64,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{CONTRACT}",
    )];
    fake.store_outcome.unsupported = true;
    assert_app_source_contract(&fake as &dyn AppSourceProvider, true);
}
