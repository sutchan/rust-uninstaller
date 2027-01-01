// crates/uninstaller-app/src/state/mod.rs v0.1.0
//! 应用状态层（T12）：`AppState`、行缓存与扫描桥。

mod app_state;
mod scan_bridge;
mod view_cache;

pub use app_state::AppState;
pub use view_cache::GROUP_ORDER;
