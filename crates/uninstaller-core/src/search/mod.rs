// crates/uninstaller-core/src/search/mod.rs v0.1.0
//! 搜索与去重内核：名称归一化、去重键与 `AppId`、模糊匹配、分组内筛选
//! （docs/ARCHITECTURE.md §3、§9.1、§15.4；FR-01、FR-02）。

pub mod dedup;
pub mod filter;
pub mod fuzzy;
pub mod normalize;

pub use dedup::{DedupAnchor, DedupKey, app_id_for, backup_file_name, icon_cache_key};
pub use filter::{Filter, SearchHit, search, search_apps};
pub use fuzzy::{fuzzy_match, fuzzy_match_fields};
pub use normalize::{normalize_name, normalize_path_for_compare};

#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "tests_filter.rs"]
mod tests_filter;
