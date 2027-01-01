// crates/uninstaller-app/src/state/mod.rs v0.1.1
//! 应用状态层：`AppState`、行缓存、扫描桥、跳转动作（T13）与配置落盘（T13）。

pub mod actions;
mod app_state;
mod config_io;
mod scan_bridge;
mod view_cache;

pub use app_state::AppState;
pub use config_io::{load_config, save_config};
pub use view_cache::GROUP_ORDER;
