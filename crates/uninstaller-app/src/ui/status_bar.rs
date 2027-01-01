// crates/uninstaller-app/src/ui/status_bar.rs v0.1.1
//! 状态栏右段（T12）：共 N 项 · 已选 M 项 · 合计大小 · 估算 K 项 + 页脚版本 `app-version-footer`。
//!
//! 由 `shell` 放在底部单行的右侧（左侧是 `group-switcher`），因此只铺右对齐内容。

use egui::{Align, Layout, Ui};

use crate::{state::AppState, ui::format, ui::ids};

/// 绘制统计与页脚版本（右对齐）。
pub fn show(ui: &mut Ui, state: &AppState) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.push_id(ids::APP_VERSION_FOOTER, |ui| {
            ui.label(egui::RichText::new(&state.footer).weak());
        });
        ui.label(format!(
            "共 {} 项 · 已选 {} 项 · 合计 {} · 估算 {} 项",
            state.visible_len(),
            state.selection.len(),
            format::human_size(state.visible_size_bytes()),
            state.visible_estimated()
        ));
    });
}
