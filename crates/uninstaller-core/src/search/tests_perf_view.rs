// crates/uninstaller-core/src/search/tests_perf_view.rs v0.1.0
//! 万级条目搜索 + 排序纯逻辑性能回归（NFR-01 / AC-02-1：搜索 ≤100ms，P95）。
//!
//! 只测量 core 的匹配、得分排序与筛选排序 CPU 逻辑；UI 绘制与端到端呈现属 T12/T16
//! 的 TC-PERF-004，本用例的超限只作回归护栏，不替代基准机实测。

#![allow(clippy::unwrap_used)]

use std::time::Instant;

use crate::types::config_view::{SortDirection, SortField, SortState};
use crate::types::group::AppGroup;

use super::testkit::{make_app, set_path, set_publisher, set_size};
use super::view::ListView;

/// 采样轮数。
const SAMPLE_ROUNDS: usize = 5;

/// 判据预算（NFR-01 / AC-02-1）：优化构建 `--release` 下生效。
const BUDGET_MS: u128 = 100;

/// `dev` profile 回归护栏（非验收判据；未优化构建比 release 慢 2~4 倍，超此值说明算法退步）。
const DEV_REGRESSION_GUARD_MS: u128 = 400;

/// 构造万级条目（名称/发布者/安装路径多字段可比）。
fn dataset(count: usize) -> Vec<crate::types::app::InstalledApp> {
    (0..count)
        .map(|index| {
            let mut app = make_app(
                &format!("a-{index}"),
                &format!("Perf Sample Application {index}"),
                AppGroup::Apps,
            );
            set_publisher(&mut app, &format!("Perf Publisher {}", index % 20));
            set_path(
                &mut app,
                &format!("C:\\Program Files\\PerfApp\\perf-{index}"),
            );
            set_size(&mut app, 1_024 * (index as u64 % 512 + 1));
            app
        })
        .collect()
}

/// 取 95 分位（最近秩法：升序第 `ceil(0.95 * n) - 1` 项）。
fn percentile95(samples_ms: &[u128]) -> u128 {
    let mut sorted: Vec<u128> = samples_ms.to_vec();
    sorted.sort_unstable();
    let n = sorted.len().max(1);
    let rank = (n * 95).div_ceil(100).max(1) - 1;
    sorted.get(rank).copied().unwrap_or(0)
}

#[test]
fn search_10k_entries_meets_100ms_budget() {
    let apps = dataset(10_000);
    let mut view = ListView::new(AppGroup::Apps);
    view.set_sort(SortState {
        field: SortField::Size,
        direction: SortDirection::Descending,
    });
    view.set_query("perf sample 9999");
    // 预热：首轮分配与归一化缓存
    assert!(!view.rows(&apps).is_empty());

    let mut samples_ms: Vec<u128> = Vec::with_capacity(SAMPLE_ROUNDS);
    let mut matched = 0usize;
    for _ in 0..SAMPLE_ROUNDS {
        let start = Instant::now();
        matched = view.rows(&apps).len();
        samples_ms.push(start.elapsed().as_millis());
    }
    let p95 = percentile95(&samples_ms);
    // 未优化构建不参与 ≤100ms 验收（`dev` profile 只做退步护栏），优化构建按 NFR-01 判定
    let (budget, profile) = if cfg!(debug_assertions) {
        (DEV_REGRESSION_GUARD_MS, "dev")
    } else {
        (BUDGET_MS, "release")
    };
    eprintln!(
        "SEARCH_10K_P95_MS={p95} (budget={budget}ms, profile={profile}, rounds={SAMPLE_ROUNDS}, \
         samples_ms={samples_ms:?}, entries=10000, matched={matched})"
    );
    assert!(matched >= 1, "查询至少应命中 1 条");
    assert!(
        p95 <= budget,
        "万级条目搜索 P95 超限（{profile}）: {p95}ms > {budget}ms"
    );
}
