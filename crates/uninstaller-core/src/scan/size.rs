// crates/uninstaller-core/src/scan/size.rs v0.1.0
//! 大小估算预算与阶段 B 估算编排（docs/ARCHITECTURE.md §9.1、PRD FR-01 规则 4）。
//!
//! 目录遍历由平台层回调提供（core 无 I/O）；本模块施加深度/条目/时间上限，
//! 超限即停止并标记「估算」，目录不存在或不可读则记录 `scan.size_unavailable` Warn
//! 与降级原因，绝不中断整体扫描（AC-01-4）。

use crate::errors::codes::SCAN_SIZE_UNAVAILABLE;
use crate::types::app::{InstalledApp, SizeUnavailable};

use super::ScanDegradation;

/// 阶段 B 目录遍历预算（docs/ARCHITECTURE.md §9.1）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeBudget {
    /// 最大递归深度。
    pub max_depth: u8,
    /// 最大遍历条目数。
    pub max_entries: u32,
    /// 单次遍历时间预算（毫秒）。
    pub budget_ms: u64,
}

impl Default for SizeBudget {
    fn default() -> Self {
        Self {
            max_depth: 8,
            max_entries: 50_000,
            budget_ms: 2_000,
        }
    }
}

/// 判断当前遍历是否仍在预算内；超限返回 `false` 触发「估算」标记。
#[must_use]
pub fn within_budget(budget: &SizeBudget, depth: u8, visited: u32, elapsed_ms: u64) -> bool {
    depth <= budget.max_depth && visited <= budget.max_entries && elapsed_ms <= budget.budget_ms
}

/// 对尚无大小的应用调用估算回调；失败仅记 Warn + 降级标记。
///
/// 回调签名为 `Fn(&str) -> Result<u64, SizeUnavailable>`，路径为空时直接跳过。
pub fn apply_estimated_sizes(
    apps: &mut [InstalledApp],
    budget: &SizeBudget,
    estimator: &dyn Fn(&str) -> Result<u64, SizeUnavailable>,
) -> Vec<ScanDegradation> {
    let mut degradations = Vec::new();
    for app in apps.iter_mut() {
        if app.size_bytes.is_some() {
            continue;
        }
        let Some(path) = app
            .install_location
            .as_deref()
            .filter(|p| !p.trim().is_empty())
        else {
            continue;
        };
        // 预算对象随估算回调一并交给平台侧实现；此处校验非零预算防御退化配置
        if budget.max_depth == 0 || budget.max_entries == 0 {
            app.size_is_estimated = true;
            app.size_unavailable_reason = Some(SizeUnavailable::EnumerationLimit);
            degradations.push(ScanDegradation {
                code: SCAN_SIZE_UNAVAILABLE,
                target: path.to_string(),
                message: "大小估算预算为零，已标记估算上限".to_string(),
            });
            // 与 Err 分支保持一致：降级同时输出 Warn 日志
            crate::scan::pipeline::warn_degradation(
                SCAN_SIZE_UNAVAILABLE,
                path,
                "大小估算预算为零，已降级标记为估算上限",
            );
            continue;
        }
        match estimator(path) {
            Ok(bytes) => {
                app.size_bytes = Some(bytes);
                app.size_is_estimated = true;
                app.size_unavailable_reason = None;
                app.install_location_exists = true;
            }
            Err(reason) => {
                app.size_unavailable_reason = Some(reason);
                degradations.push(ScanDegradation {
                    code: SCAN_SIZE_UNAVAILABLE,
                    target: path.to_string(),
                    message: format!("安装目录大小不可用: {reason:?}"),
                });
                crate::scan::pipeline::warn_degradation(
                    SCAN_SIZE_UNAVAILABLE,
                    path,
                    "安装目录大小不可用，已降级标记",
                );
            }
        }
    }
    degradations
}
