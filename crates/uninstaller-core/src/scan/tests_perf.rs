// crates/uninstaller-core/src/scan/tests_perf.rs v0.1.0
//! 阶段 A 万级条目纯逻辑性能回归（NFR-01 / PRD :416：缓存预热后 P95 ≤3s）。
//!
//! 只测量 core 的归一化、去重与分组 CPU 逻辑，不访问真实注册表或文件系统。

#![allow(clippy::unwrap_used)]

use std::time::Instant;

use crate::provider::records::{RawAppRecord, StoreScanOutcome};
use crate::types::app::AppArch;
use crate::types::group::{AppSource, AppSourceKind};

use super::{source_fingerprint, ScanConfig, ScanPipeline};

fn synthetic_record(index: usize) -> RawAppRecord {
    let kind = match index % 4 {
        0 => AppSourceKind::RegistryUninstall64,
        1 => AppSourceKind::RegistryUninstall32,
        2 => AppSourceKind::MsiProduct,
        _ => AppSourceKind::AppxPackage,
    };
    let key = format!("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ru-perf-{index}");
    RawAppRecord {
        source: Some(AppSource::new(kind, key, false)),
        display_name: format!("Perf Sample Application {index}"),
        publisher: format!("Perf Publisher {}", index % 20),
        display_version: format!("{}.{}.{}", index % 9, index % 7, index % 5),
        install_location: format!("C:\\Program Files\\PerfApp\\app-{index}"),
        uninstall_command: format!("\"C:\\Program Files\\PerfApp\\app-{index}\\unins000.exe\""),
        quiet_uninstall_command: String::new(),
        modify_command: String::new(),
        product_code: if kind == AppSourceKind::MsiProduct {
            format!("{{00000000-0000-4000-8000-{index:012}}}")
        } else {
            String::new()
        },
        install_date: String::new(),
        estimated_size_kb: Some(2_048 + (index as u64 % 100)),
        system_component: index % 17 == 0,
        no_remove: false,
        no_modify: false,
        hidden: false,
        url_info_about: String::new(),
        url_update_info: String::new(),
        url_help: String::new(),
        architecture: AppArch::X64,
        is_appx: kind == AppSourceKind::AppxPackage,
    }
}

#[test]
fn stage_a_10k_records_meets_3s_budget_and_group_invariant() {
    let records: Vec<RawAppRecord> = (0..10_000).map(synthetic_record).collect();
    let pipeline = ScanPipeline::new(ScanConfig::default());
    // 预热：JIT/首次分配与缓存指纹基线
    let warm = pipeline.stage_a(&records[..64], &StoreScanOutcome::default());
    let fp = source_fingerprint(&warm.apps);
    let _ = pipeline.stage_a_from_cache(&warm.apps, &fp, &[]);

    let start = Instant::now();
    let result = pipeline.stage_a(&records, &StoreScanOutcome::default());
    let elapsed = start.elapsed();
    eprintln!(
        "STAGE_A_10K_MS={} (budget=3000ms, records={}, deduped={})",
        elapsed.as_millis(),
        result.total_raw,
        result.apps.len()
    );
    assert_eq!(result.apps.len(), 10_000, "合成记录去重键应互异");
    assert_eq!(result.groups.total(), result.apps.len());
    assert_eq!(result.completion_rate_percent(), 100);
    assert!(
        elapsed.as_millis() <= 3_000,
        "阶段 A 万级条目纯逻辑耗时超限: {}ms",
        elapsed.as_millis()
    );
}
