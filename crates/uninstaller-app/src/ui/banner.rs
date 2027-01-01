// crates/uninstaller-app/src/ui/banner.rs v0.1.0
//! `permission-banner`（T12）：只读模式/权限不足说明与提权入口占位（提权流程属 T13）。
//!
//! 只在 `PlatformCapabilities.read_only` 为真时出现；不可写时明确告知哪些操作被禁用。

use egui::Ui;

use crate::{state::AppState, ui::ids};

/// 条件渲染权限横幅。
pub fn show(ui: &mut Ui, state: &AppState) {
    if !state.capabilities.read_only {
        return;
    }
    ui.push_id(ids::PERMISSION_BANNER, |ui| {
        egui::Frame::new()
            .fill(ui.visuals().warn_fg_color.gamma_multiply(0.12))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("当前为只读模式：卸载、强制删除与启动项修改不可用。")
                            .color(ui.visuals().warn_fg_color),
                    );
                    ui.add_enabled(false, egui::Button::new("以管理员身份重新启动"))
                        .on_disabled_hover_text("提权引导将在 T13 接入");
                });
            });
    });
}
