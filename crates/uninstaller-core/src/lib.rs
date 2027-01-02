// crates/uninstaller-core/src/lib.rs v0.1.0
//! `uninstaller-core`：rust-uninstaller 的纯逻辑层。
//!
//! 边界（docs/ARCHITECTURE.md §2/§7.2、docs/IMPLEMENTATION-SPEC.md §7.2）：
//! - 不 `use windows::*`，不依赖 `rusqlite`、不依赖 `crossbeam-channel`；
//! - **禁止 `unsafe`**（`#![forbid(unsafe_code)]`，GATE-02 红线）；
//! - 平台能力一律经 [`provider`] 的 trait 调用，核心规则可在任意平台单测。
#![forbid(unsafe_code)]

pub mod config;
pub mod db;
pub mod errors;
pub mod i18n;
pub mod policy;
pub mod provider;
pub mod scan;
pub mod search;
pub mod types;
pub mod version;

/// 常用类型的统一出口（避免调用方到处拼模块路径）。
pub mod prelude {
    pub use crate::db::{DbReply, DbRequest, DbSink};
    pub use crate::errors::{CoreError, ErrorCode, ErrorDetail};
    pub use crate::i18n::{validate_language, Locale};
    pub use crate::policy::risk::{RiskInput, RiskVerdict};
    pub use crate::policy::safe::{SafePath, SafeRegKey};
    pub use crate::policy::PolicyGateway;
    pub use crate::scan::{
        cache_is_fresh, cache_is_usable, source_fingerprint, GroupCounts, ScanConfig,
        ScanDegradation, ScanPipeline, ScanResult, SelectionTotals, CACHE_TTL_SECONDS,
    };
    pub use crate::search::dedup::{app_id_for, DedupAnchor, DedupKey};
    pub use crate::types::cleanup::{CleanupItem, CleanupKind, CleanupOrigin, RiskLevel};
    pub use crate::types::config::AppConfig;
    pub use crate::types::group::{AppGroup, AppSource, AppSourceKind};
}
