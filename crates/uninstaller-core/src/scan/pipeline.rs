// crates/uninstaller-core/src/scan/pipeline.rs v0.1.0
//! 扫描管线编排：阶段 A（缓存预热/快速枚举）与阶段 B（补充来源/大小估算/D7 清理项）。
//!
//! 单个损坏键或不可读字段只产生 Warn 与降级标记，扫描完成率恒为 100%（AC-01-4）。

use crate::errors::codes::{SCAN_SOURCE_DEGRADED, SCAN_STORE_UNSUPPORTED};
use crate::errors::ErrorCode;
use crate::provider::records::{RawAppRecord, StoreScanOutcome};
use crate::types::app::{InstalledApp, SizeUnavailable};
use crate::types::trace::TraceRecord;

use super::cleanup::{cleanup_item_from_trace, selection_totals, RiskContext};
use super::convert::dedup_key_of;
use super::degrade_log::log_isolated;
use super::group::group_counts;
use super::size::{apply_estimated_sizes, SizeBudget};
use super::{ScanConfig, ScanDegradation, ScanResult};

/// 扫描管线（纯逻辑，可注入平台产出的原始记录与大小估算回调）。
#[derive(Clone, Copy, Debug, Default)]
pub struct ScanPipeline {
    /// 扫描配置。
    pub config: ScanConfig,
}

impl ScanPipeline {
    /// 新建管线。
    #[must_use]
    pub fn new(config: ScanConfig) -> Self {
        Self { config }
    }

    /// 当前扫描时刻（UTC Unix 秒）。
    #[must_use]
    pub fn now_seconds(config: &ScanConfig) -> i64 {
        config.now / 1000
    }

    /// 阶段 A：缓存预热路径。指纹一致时直接复用缓存条目，附加来源另行合并。
    #[must_use]
    pub fn stage_a_from_cache(
        &self,
        cached: &[InstalledApp],
        fingerprint: &str,
        extra_records: &[RawAppRecord],
    ) -> ScanResult {
        let mut result = ScanResult {
            completed: true,
            ..ScanResult::default()
        };
        let actual = super::source_fingerprint(cached);
        if cached.is_empty() || fingerprint.is_empty() || actual != fingerprint {
            let mut full = self.stage_a(extra_records, &StoreScanOutcome::default());
            self.degrade(
                &mut full,
                SCAN_SOURCE_DEGRADED,
                "apps_cache",
                "缓存指纹不匹配或为空，回退全量枚举",
            );
            return full;
        }
        let (apps, isolated) = super::dedup::merge_installed_with_records_isolated(
            cached,
            extra_records,
            &self.config,
        );
        result.apps = apps;
        log_isolated(&mut result.degradations, isolated);
        result.groups = group_counts(&result.apps);
        result.total_raw = cached.len() + extra_records.len();
        result
    }

    /// 阶段 A：枚举结果归一化、去重、分组；Store 降级只记 Warn 不中断。
    #[must_use]
    pub fn stage_a(&self, records: &[RawAppRecord], store: &StoreScanOutcome) -> ScanResult {
        let mut result = ScanResult {
            completed: true,
            total_raw: records.len() + store.records.len(),
            ..ScanResult::default()
        };
        if store.unsupported {
            self.degrade(
                &mut result,
                SCAN_STORE_UNSUPPORTED,
                "store_apps",
                "当前系统不支持 Store 包能力",
            );
        } else if let Some(reason) = store.degraded.as_deref() {
            self.degrade(
                &mut result,
                SCAN_SOURCE_DEGRADED,
                "store_apps",
                &format!("Store 包扫描降级: {reason}"),
            );
        }
        let mut all = records.to_vec();
        all.extend(store.records.iter().cloned());
        let (apps, isolated) = super::dedup::merge_records_isolated(&all, &self.config);
        result.apps = apps;
        log_isolated(&mut result.degradations, isolated);
        result.groups = group_counts(&result.apps);
        result
    }

    /// 阶段 B：补充来源、大小估算与 D7 清理项构造。
    pub fn stage_b(
        &self,
        result: &mut ScanResult,
        extra_records: &[RawAppRecord],
        traces: &[TraceRecord],
        ctx: &RiskContext,
        estimator: &dyn Fn(&str) -> Result<u64, SizeUnavailable>,
    ) {
        if !extra_records.is_empty() {
            let (apps, isolated) = super::dedup::merge_installed_with_records_isolated(
                &result.apps,
                extra_records,
                &self.config,
            );
            result.apps = apps;
            result.total_raw += extra_records.len();
            log_isolated(&mut result.degradations, isolated);
        }
        if self.config.estimate_sizes {
            let degradations =
                apply_estimated_sizes(&mut result.apps, &SizeBudget::default(), estimator);
            result.degradations.extend(degradations);
        }
        result.cleanup_items = self.build_cleanup_items(&result.apps, traces, ctx);
        result.selection = selection_totals(&result.cleanup_items);
        result.groups = group_counts(&result.apps);
        result.completed = true;
    }

    /// 增量刷新：仅替换受影响来源键对应条目，不重建全表（AC-01-3）。
    pub fn incremental_refresh(&self, result: &mut ScanResult, changed: &[RawAppRecord]) {
        let (incoming, isolated) = super::dedup::merge_records_isolated(changed, &self.config);
        log_isolated(&mut result.degradations, isolated);
        for app in incoming {
            let key = dedup_key_of(&app);
            if let Some(pos) = result.apps.iter().position(|a| dedup_key_of(a) == key) {
                result.apps[pos] = app;
            } else {
                result.apps.push(app);
            }
        }
        super::dedup_merge::sort_apps(&mut result.apps);
        result.groups = group_counts(&result.apps);
    }

    /// 记录一条 Warn 降级并保持扫描继续。
    pub fn degrade(&self, result: &mut ScanResult, code: ErrorCode, target: &str, message: &str) {
        warn_degradation(code, target, message);
        result.degradations.push(ScanDegradation {
            code,
            target: target.to_string(),
            message: message.to_string(),
        });
    }

    /// 按安装路径前缀把追踪记录归属到应用；无匹配时归入首条应用。
    fn build_cleanup_items(
        &self,
        apps: &[InstalledApp],
        traces: &[TraceRecord],
        ctx: &RiskContext,
    ) -> Vec<crate::types::cleanup::CleanupItem> {
        let Some(first) = apps.first() else {
            return Vec::new();
        };
        traces
            .iter()
            .map(|rec| {
                let norm = crate::search::normalize::normalize_path_for_compare(&rec.path);
                let owner = apps
                    .iter()
                    .find(|a| {
                        a.install_location
                            .as_deref()
                            .is_some_and(|loc| norm.starts_with(&loc.to_lowercase()))
                    })
                    .unwrap_or(first);
                cleanup_item_from_trace(rec, owner, ctx)
            })
            .collect()
    }
}

/// 统一输出 `scan.*` Warn 日志（稳定错误码可在日志中检索）。
pub use super::degrade_log::{warn_degradation, ScanTimestamp};
