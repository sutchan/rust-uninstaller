// crates/uninstaller-app/src/state/scan_bridge.rs v0.1.1
//! 扫描桥（T12）：把 `uninstaller-platform` 的真实枚举结果送进 core 扫描管线。
//!
//! 职责边界：只做「平台枚举 → `ScanPipeline::stage_a` → `Vec<InstalledApp>`」的接线，
//! 大小估算（阶段 B）与追踪归并留到 T13；失败只降级不中断（AC-01-4）。

use std::time::Instant;

use uninstaller_core::provider::{AppSourceProvider, PlatformProvider, StoreScanOutcome};
use uninstaller_core::scan::{ScanConfig, ScanPipeline};
use uninstaller_core::types::app::InstalledApp;
use uninstaller_core::types::config::AppConfig;
use uninstaller_platform::WindowsProvider;

use crate::i18n::{keys, tf};

use super::app_state::AppState;

/// 一次扫描的结果摘要。
#[derive(Debug, Default)]
pub struct ScanOutcome {
    /// 去重后的条目。
    pub apps: Vec<InstalledApp>,
    /// 原始记录总数（含 Store 包）。
    pub total_raw: usize,
    /// 降级条数（Warn 级）。
    pub degradations: usize,
    /// 扫描耗时（毫秒）。
    pub elapsed_ms: f64,
    /// 扫描是否完成（恒为 `true`，降级单独计数）。
    pub completed: bool,
}

/// 用真实 Windows 数据源执行阶段 A 扫描。
#[must_use]
pub fn scan(config: &AppConfig) -> ScanOutcome {
    let started = Instant::now();
    let provider = WindowsProvider::new();
    let mut records = provider.scan_registry_views();
    records.extend(provider.scan_msi_products());
    let store = if config.scan.include_store {
        provider.scan_store_packages()
    } else {
        StoreScanOutcome::default()
    };
    let pipeline = ScanPipeline::new(ScanConfig {
        now: provider.clock().now_utc(),
        recent_install_days: config.scan.recent_install_days,
        estimate_sizes: false,
    });
    let result = pipeline.stage_a(&records, &store);
    ScanOutcome {
        total_raw: result.total_raw,
        degradations: result.degradations.len(),
        elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
        completed: result.completed,
        apps: result.apps,
    }
}

impl AppState {
    /// 重新扫描并刷新列表（F5 与工具栏「刷新」：始终全量，TC-DB-009）。
    pub fn refresh(&mut self) {
        let outcome = scan(&self.config);
        self.apply_outcome(outcome);
    }

    /// 把一次扫描结果落到状态上（前台刷新与后台扫描共用一条收口）。
    pub fn apply_outcome(&mut self, outcome: ScanOutcome) {
        self.last_scan_ms = outcome.elapsed_ms;
        self.set_apps(outcome.apps);
        self.scanned = true;
        let key = if outcome.completed {
            keys::STATUS_SCAN_DONE
        } else {
            keys::STATUS_SCAN_INCOMPLETE
        };
        self.status = tf(
            key,
            &[
                &self.apps.len().to_string(),
                &outcome.total_raw.to_string(),
                &outcome.degradations.to_string(),
                &format!("{:.0}", outcome.elapsed_ms),
            ],
        );
        if let Some(db) = &self.db {
            db.upsert(&self.apps);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::scan;
    use uninstaller_core::types::config::AppConfig;

    /// 真实注册表扫描：本机（Win10 x64）至少应枚举出 1 条卸载键。
    #[test]
    fn live_scan_enumerates_registry_entries() {
        let outcome = scan(&AppConfig::default());
        assert!(outcome.completed, "扫描必须完成（AC-01-4）");
        assert!(
            outcome.total_raw > 0,
            "真实注册表应至少有 1 条卸载键记录，实际 {}",
            outcome.total_raw
        );
        let unique_ids: HashSet<&str> = outcome.apps.iter().map(|app| app.id.as_str()).collect();
        assert_eq!(outcome.apps.len(), unique_ids.len(), "条目 id 必须唯一");
    }
}
