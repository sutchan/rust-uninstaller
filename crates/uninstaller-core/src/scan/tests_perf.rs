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
    let key =
        format!("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ru-perf-{index}");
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
        system_component: index.is_multiple_of(17),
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

    // 采样 5 轮取 P95（95 分位 = 升序第 ceil(0.95*n)-1 项）
    let mut samples_ms: Vec<u128> = Vec::with_capacity(SAMPLE_ROUNDS);
    let mut deduped = 0usize;
    for _ in 0..SAMPLE_ROUNDS {
        let start = Instant::now();
        let result = pipeline.stage_a(&records, &StoreScanOutcome::default());
        samples_ms.push(start.elapsed().as_millis());
        deduped = result.apps.len();
        assert_eq!(result.total_raw, 10_000);
        assert_eq!(result.groups.total(), result.apps.len());
        assert_eq!(result.completion_rate_percent(), 100);
    }
    let p95 = percentile95(&samples_ms);
    eprintln!(
        "STAGE_A_10K_P95_MS={p95} (budget=3000ms, rounds={SAMPLE_ROUNDS}, samples_ms={samples_ms:?}, \
         records=10000, deduped={deduped})"
    );
    assert_eq!(deduped, 10_000, "合成记录去重键应互异");
    assert!(p95 <= 3_000, "阶段 A 万级条目 P95 超限: {p95}ms");
}

/// 采样轮数（阶段 A 纯逻辑回归）。
const SAMPLE_ROUNDS: usize = 5;

/// 取 95 分位（最近秩法：升序第 `ceil(0.95 * n) - 1` 项）。
fn percentile95(samples_ms: &[u128]) -> u128 {
    let mut sorted: Vec<u128> = samples_ms.to_vec();
    sorted.sort_unstable();
    let n = sorted.len().max(1);
    let rank = (n * 95).div_ceil(100).max(1) - 1;
    sorted.get(rank).copied().unwrap_or(0)
}
