// crates/uninstaller-app/src/ui/group_switcher.rs v0.1.0
//! `group-switcher`（T12）：底部分组切换，计数 = 该组去重后条目数（AC-01-2）。
//!
//! 切换保留搜索词、筛选开关与排序（TC-SEARCH-004）；Store 组在 Win7 不渲染（T15 按能力探测处理）。

use egui::Ui;

use crate::{state::AppState, state::GROUP_ORDER, ui::format, ui::ids};

/// 绘制四分组按钮。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.push_id(ids::GROUP_SWITCHER, |ui| {
        ui.horizontal(|ui| {
            for group in GROUP_ORDER {
                let selected = state.view.group() == group;
                let label = format!(
                    "{} ({})",
                    format::group_label(group),
                    state.group_total(group)
                );
                if ui.selectable_label(selected, label).clicked() {
                    state.set_group(group);
                }
            }
        });
    });
}
