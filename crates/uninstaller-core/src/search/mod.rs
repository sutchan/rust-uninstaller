// crates/uninstaller-core/src/search/mod.rs v0.1.0
//! 搜索与去重内核：名称归一化、去重键与 `AppId`、模糊匹配、分组内筛选、
//! 排序与列表视图状态记忆（T11）（docs/ARCHITECTURE.md §3、§9.1、§15.4；FR-01、FR-02）。

pub mod dedup;
pub mod filter;
pub mod fuzzy;
pub mod normalize;
pub mod query;
pub mod sort;
pub mod view;
mod view_rows;

pub use dedup::{app_id_for, backup_file_name, icon_cache_key, DedupAnchor, DedupKey};
pub use filter::{filter_apps, passes, search, search_apps, Filter, SearchHit};
pub use fuzzy::{fuzzy_match, fuzzy_match_fields, Matcher};
pub use normalize::{normalize_name, normalize_path_for_compare};
pub use query::{Query, MAX_QUERY_CHARS};
pub use sort::{compare_apps, sort_apps, sorted_indices};
pub use view::{ColumnKind, EmptyState, ListView, MIN_COLUMN_PX};

#[cfg(test)]
mod testkit;
#[cfg(test)]
mod tests;
#[cfg(test)]
#[path = "tests_filter.rs"]
mod tests_filter;
#[cfg(test)]
#[path = "tests_perf_view.rs"]
mod tests_perf_view;
#[cfg(test)]
#[path = "tests_query.rs"]
mod tests_query;
#[cfg(test)]
#[path = "tests_sort.rs"]
mod tests_sort;
#[cfg(test)]
#[path = "tests_view.rs"]
mod tests_view;
