// crates/uninstaller-app/src/main.rs v0.1.0
//! `rust-uninstaller` 可执行入口（T12：egui 应用骨架与列表 UI）。
//!
//! 职责边界（`docs/ARCHITECTURE.md` §4.2）：
//! - 本文件只负责启动 eframe 窗口并把 `UiApp` 交给运行循环；
//! - 界面状态、扫描桥与 UI 模块分别在 `src/state/*`、`src/ui/*`；
//! - CLI（`src/cli.rs`）、单实例（`src/single_instance.rs`）、`DbActor` 属 T13/T14。

mod app;
mod i18n;
mod state;
mod ui;
mod version;

#[cfg(test)]
mod test_fixture;

use app::UiApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([880.0, 560.0])
            .with_title(version::window_title()),
        ..Default::default()
    };
    eframe::run_native(
        "rust-uninstaller",
        options,
        Box::new(|cc| Ok(Box::new(UiApp::new(cc)))),
    )
}
