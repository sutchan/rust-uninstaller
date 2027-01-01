// crates/uninstaller-app/src/app.rs v0.1.0
//! eframe 应用对象（T12）：持有 `AppState`，把每帧交给 `ui::show`。
//!
//! kittest 通过 `Harness::builder().build_eframe(UiApp::new)` 复用同一对象，
//! 因此界面逻辑有且只有一条渲染路径。

use uninstaller_core::provider::PlatformProvider;
use uninstaller_platform::WindowsProvider;

use crate::{state::AppState, ui};

/// 主应用。
pub struct UiApp {
    /// 全部界面状态。
    pub state: AppState,
}

impl UiApp {
    /// 生产入口：读取平台能力并构造首帧状态（首帧自动扫描真实数据源）。
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::fonts::install(&cc.egui_ctx);
        let provider = WindowsProvider::new();
        let mut state = AppState::new(Default::default(), provider.capabilities());
        state.scan_on_start = true;
        Self { state }
    }

    /// 离线入口（测试/夹具）：不访问注册表。
    #[cfg(test)]
    #[must_use]
    pub fn offline(apps: Vec<uninstaller_core::types::app::InstalledApp>) -> Self {
        Self {
            state: AppState::with_apps(apps),
        }
    }
}

impl eframe::App for UiApp {
    /// eframe 0.38 的根视图入口：把根 `Ui` 交给界面层布局。
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.state.scan_on_start && !self.state.scanned {
            self.state.refresh();
        }
        ui::show(ui, &mut self.state);
    }
}
