// crates/uninstaller-core/src/policy/mod.rs v0.1.0
//! 策略子系统：风险分级、保护表、SafePath/SafeRegKey 与统一网关
//! （docs/ARCHITECTURE.md §8、docs/DATA-MODEL.md §3.3~§3.5）。

pub mod gateway;
pub mod protected;
pub mod protected_lists;
pub mod risk;
pub mod rule;
pub mod safe;

#[cfg(test)]
mod gateway_tests;
#[cfg(test)]
mod risk_tests;
#[cfg(test)]
mod safe_tests;

pub use gateway::PolicyGateway;
pub use protected::ProtectedRules;
pub use risk::{classify, default_selected, RiskInput, RiskVerdict};
pub use rule::ExclusionRules;
pub use safe::{SafePath, SafeRegKey};
