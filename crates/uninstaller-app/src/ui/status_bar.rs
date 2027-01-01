// crates/uninstaller-app/src/ui/status_bar.rs v0.1.0
//! 状态栏（T12）：共 N 项 · 已选 M 项 · 合计大小 · 估算 K 项 · 扫描状态 + 页脚版本 `app-version-footer`。

use egui::{Align, Layout, Ui};

use crate::{state::AppState, ui::format, ui::ids};

/// 绘制状态栏。
pub fn show(ui: &mut Ui, state: &AppState) {
    eprintln!("[d] status area={:?}", ui.max_rect());
    ui.horizontal(|ui| {
        let resp = ui.label(format!(
            "共 {} 项 · 已选 {} 项 · 合计 {} · 估算 {} 项",
            state.visible_len(),
            state.selection.len(),
            format::human_size(state.visible_size_bytes()),
            state.visible_estimated()
        ));
        eprintln!("[d] counts rect={:?}", resp.rect);
        if !state.status.is_empty() {
            ui.separator();
            ui.add(egui::Label::new(egui::RichText::new(&state.status).weak()).truncate());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.push_id(ids::APP_VERSION_FOOTER, |ui| {
                ui.label(egui::RichText::new(&state.footer).weak());
            });
        });
    });
}
