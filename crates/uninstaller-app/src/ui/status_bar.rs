// crates/uninstaller-app/src/ui/status_bar.rs v0.1.3
//! 状态栏右段（T12）：共 N 项 · 合计大小 + 页脚版本 `app-version-footer`。
//!
//! 由 `shell` 放在底部页脚行的右侧（左侧是 `group-switcher`）；「已选 N 项」与扫描状态
//! 放在筛选栏右侧，避免同一行文本互相挤压。此处按左到右顺序直接排布，供外层行布局调用。

use egui::Ui;

use crate::{
    i18n::{keys, tf},
    state::AppState,
    ui::format,
    ui::ids,
};

/// 绘制统计与页脚版本（在调用方给出的剩余宽度内从右向左收拢）。
pub fn show(ui: &mut Ui, state: &AppState) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.push_id(ids::APP_VERSION_FOOTER, |ui| {
            ui.label(egui::RichText::new(&state.footer).weak());
        });
        let mut text = tf(
            keys::LABEL_TOTAL,
            &[
                &state.visible_len().to_string(),
                &format::human_size(state.visible_size_bytes()),
            ],
        );
        let estimated = state.visible_estimated();
        if estimated > 0 {
            text.push_str(&tf(keys::LABEL_ESTIMATED, &[&estimated.to_string()]));
        }
        ui.label(text);
    });
}
