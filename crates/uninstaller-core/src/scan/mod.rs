// crates/uninstaller-core/src/scan/mod.rs v0.1.0
//! 扫描与去重纯逻辑（T10；docs/ARCHITECTURE.md §9.1、docs/PRD.md AC-01-2/3/4、
//! docs/DATA-MODEL.md §2.2/§3.1/§3.2）。
//!
//! core 不访问注册表与文件系统：平台层提供 `RawAppRecord` 与大小估算回调，
//! 本模块负责阶段 A（缓存预热 / 快速枚举 → 归一化去重 → 四类分组）、
//! 阶段 B（补充来源 / 大小估算 / D7 清理项构造）与 `apps_cache` 来源指纹。

pub mod cleanup;
pub mod convert;
pub mod convert_date;
pub mod dedup;
pub mod dedup_merge;
pub mod degrade_log;
pub mod group;
pub mod isolate;
pub mod pipeline;
pub mod size;

use sha2::{Digest, Sha256};

use crate::errors::ErrorCode;
use crate::provider::records::Timestamp;
use crate::types::cleanup::CleanupItem;
use crate::types::group::AppGroup;

pub use cleanup::{
    cleanup_item_from_trace, cleanup_items_from_traces, escalate_partial_path, RiskContext,
    SelectionTotals,
};
pub use group::{group_counts, GroupInput};
pub use pipeline::ScanPipeline;
pub use size::{apply_estimated_sizes, SizeBudget};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_cache;
#[cfg(test)]
mod tests_d7;
#[cfg(test)]
mod tests_group;
#[cfg(test)]
mod tests_perf;

/// 扫描配置（时钟由平台注入，core 不直接读系统时间）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanConfig {
    /// 当前 UTC 毫秒时间戳（`0` 表示未知，禁用「最近安装」判定）。
    pub now: Timestamp,
    /// 「最近安装」天数阈值（PRD FR-01 规则 6：30 天）。
    pub recent_install_days: u32,
    /// 阶段 B 是否对缺失大小的应用执行估算回调。
    pub estimate_sizes: bool,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            now: 0,
            recent_install_days: 30,
            estimate_sizes: false,
        }
    }
}

/// 四类分组计数（AC-01-2：四项之和必须等于去重后条目总数）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupCounts {
    /// `Apps` 分组计数。
    pub apps: usize,
    /// `System` 分组计数。
    pub system: usize,
    /// `Hidden` 分组计数。
    pub hidden: usize,
    /// `Store` 分组计数。
    pub store: usize,
}

impl GroupCounts {
    /// 四类总计。
    #[must_use]
    pub fn total(&self) -> usize {
        self.apps + self.system + self.hidden + self.store
    }

    /// 读取指定分组计数。
    #[must_use]
    pub fn of(&self, group: AppGroup) -> usize {
        match group {
            AppGroup::Apps => self.apps,
            AppGroup::System => self.system,
            AppGroup::Hidden => self.hidden,
            AppGroup::Store => self.store,
        }
    }
}

/// 单条降级记录（Warn 日志 + 降级标记，扫描不中断，AC-01-4）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanDegradation {
    /// 稳定错误码（如 `scan.source_degraded`）。
    pub code: ErrorCode,
    /// 降级目标（来源键或路径）。
    pub target: String,
    /// 面向日志的说明。
    pub message: String,
}

/// 一次扫描的结构化结果。
#[derive(Clone, Debug, Default)]
pub struct ScanResult {
    /// 去重后的应用条目。
    pub apps: Vec<crate::types::app::InstalledApp>,
    /// 四类分组计数。
    pub groups: GroupCounts,
    /// 降级明细（每条对应一条 Warn 日志）。
    pub degradations: Vec<ScanDegradation>,
    /// 由扫描/记录解析阶段构造的清理项（含 D7 `partial_path` 落位）。
    pub cleanup_items: Vec<CleanupItem>,
    /// 清理项勾选汇总。
    pub selection: SelectionTotals,
    /// 参与合并的原始记录数（含损坏键过滤前的量）。
    pub total_raw: usize,
    /// 扫描是否完整走完（降级不影响 `true`）。
    pub completed: bool,
}

impl ScanResult {
    /// 扫描完成率（百分比；降级容忍，正常恒为 100）。
    #[must_use]
    pub fn completion_rate_percent(&self) -> u8 {
        if self.completed {
            100
        } else {
            0
        }
    }
}

/// 缓存有效期（秒）：`apps_cache` 的 `scanned_at` 超过 7 天即视为过期
/// （`docs/QA-PLAN.md` TC-DB-009、`docs/DATA-MODEL.md` §7）。
pub const CACHE_TTL_SECONDS: i64 = 7 * 24 * 60 * 60;

/// 缓存是否仍新鲜（`now - scanned_at <= 7 天`，含未来时间戳的时钟回拨情形）。
#[must_use]
pub fn cache_is_fresh(scanned_at: i64, now_seconds: i64) -> bool {
    now_seconds.saturating_sub(scanned_at) <= CACHE_TTL_SECONDS
}

/// 缓存条目集是否可用：非空且最新一条仍在 TTL 内（TC-DB-009 的丢弃判据）。
#[must_use]
pub fn cache_is_usable(apps: &[crate::types::app::InstalledApp], now_seconds: i64) -> bool {
    apps.iter()
        .map(|app| app.scanned_at)
        .max()
        .is_some_and(|scanned_at| cache_is_fresh(scanned_at, now_seconds))
}

/// 来源指纹（`apps_cache.source_fingerprint`，B-04）：
/// 对已排序的 `id:source_keys` 序列取 `sha256` 前 16 位小写十六进制。
#[must_use]
pub fn source_fingerprint(apps: &[crate::types::app::InstalledApp]) -> String {
    let mut lines: Vec<String> = apps
        .iter()
        .map(|app| format!("{}:{}", app.id, app.source_keys.join(",")))
        .collect();
    lines.sort_unstable();
    let material = lines.join("\n");
    let digest = Sha256::digest(material.as_bytes());
    digest[..8].iter().map(|x| format!("{x:02x}")).collect()
}
