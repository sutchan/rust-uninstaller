// crates/uninstaller-app/src/ui/mod.rs v0.1.0
//! egui 界面层（T12）：`docs/ARCHITECTURE.md` §4.2 的 `src/ui/*` 文件树。
//!
//! 分工：`ids` 只放语义化 id 常量（§10 全表），`format` 只做展示格式化，
//! `shell` 负责整体布局与快捷键，其余模块各管一块区域；单文件不超过 200 行。

pub mod banner;
pub mod detail_panel;
pub mod filter_bar;
pub mod fonts;
pub mod format;
pub mod gl_error;
pub mod group_switcher;
pub mod ids;
pub mod list;
pub mod shell;
pub mod status_bar;
pub mod theme;
pub mod toolbar;
pub mod widgets;

pub use shell::show;

#[cfg(test)]
#[path = "tests_ids.rs"]
mod tests_ids;

#[cfg(test)]
#[path = "tests_perf.rs"]
mod tests_perf;

#[cfg(test)]
#[path = "tests_theme.rs"]
mod tests_theme;

#[cfg(test)]
#[path = "tests_ui.rs"]
mod tests_ui;
