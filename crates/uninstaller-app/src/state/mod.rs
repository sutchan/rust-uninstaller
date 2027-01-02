// crates/uninstaller-app/src/state/mod.rs v0.1.2
//! 应用状态层：`AppState`、行缓存、扫描桥、后台扫描、缓存 actor（T13 / T16）。

pub mod actions;
mod app_state;
mod bg_scan;
mod config_io;
pub mod db_actor;
mod scan_bridge;
mod view_cache;

pub use app_state::AppState;
pub use bg_scan::BgScan;
pub use config_io::{load_config, save_config};
pub use db_actor::{DbHandle, DbNote};
pub use view_cache::GROUP_ORDER;
