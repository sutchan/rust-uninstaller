// crates/uninstaller-platform/src/registry/mod.rs v0.1.0
//! 注册表数据源（三视图卸载键 + MSI 产品；docs/ARCHITECTURE.md §6.1）。
//!
//! 聚合与降级日志由 `WindowsProvider` 统一负责（`scan_registry_views` / `scan_msi_products`
//! 各自调用 [`RegistryOutcome::log_degradations`]），本模块不再提供会重复打印日志的第二套聚合入口。

pub mod fields;
pub mod installer_products;
pub mod read;
pub mod uninstall_keys;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_views;

use uninstaller_core::provider::records::RawAppRecord;

/// 单个来源的降级明细（Warn 日志 + 标记，不中断扫描）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegistryDegradation {
    /// 来源键或视图名。
    pub target: String,
    /// 稳定错误码字符串（`scan.source_access_denied` / `scan.source_degraded`）。
    pub code: &'static str,
    /// 说明。
    pub message: String,
}

/// 注册表扫描结果（记录 + 降级明细）。
#[derive(Clone, Debug, Default)]
pub struct RegistryOutcome {
    /// 解析出的原始记录。
    pub records: Vec<RawAppRecord>,
    /// 降级明细。
    pub degradations: Vec<RegistryDegradation>,
}

impl RegistryOutcome {
    /// 把降级明细输出为 `scan.*` Warn 日志（每个来源调用一次，避免重复日志）。
    pub fn log_degradations(&self) {
        for d in &self.degradations {
            tracing::warn!(code = d.code, target = %d.target, message = %d.message, "注册表扫描降级");
        }
    }
}
