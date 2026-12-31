// crates/uninstaller-platform/src/registry/mod.rs v0.1.0
//! 注册表数据源（三视图卸载键 + MSI 产品；docs/ARCHITECTURE.md §6.1）。

pub mod installer_products;
pub mod read;
pub mod uninstall_keys;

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
    /// 把降级明细输出为 `scan.*` Warn 日志。
    pub fn log_degradations(&self) {
        for d in &self.degradations {
            tracing::warn!(code = d.code, target = %d.target, message = %d.message, "注册表扫描降级");
        }
    }
}

/// 扫描三视图卸载键与 MSI 产品，供 `WindowsProvider` 聚合。
#[must_use]
pub fn scan_all_sources() -> RegistryOutcome {
    let mut outcome = uninstall_keys::scan_uninstall_views();
    let msi = installer_products::scan_msi_products();
    outcome.records.extend(msi.records);
    outcome.degradations.extend(msi.degradations);
    outcome.log_degradations();
    outcome
}
