// crates/uninstaller-app/src/ui/filter_bar.rs v0.1.0
//! `filter-bar` + `app-list-toolbar`（T12）：全部/Traced/最近安装三态与批量入口。
//!
//! 批量动作依赖卸载向导与批量编排（T13），此处按可用性禁用；筛选与搜索耗时显示为真实功能。

use egui::{Align, Layout, Ui};

use crate::{
    i18n::{keys, t, tf},
    state::AppState,
    ui::ids,
};

/// 绘制次级工具栏（筛选 + 批量入口 + 搜索耗时）。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.push_id(ids::APP_LIST_TOOLBAR, |ui| {
        ui.horizontal(|ui| {
            ui.push_id(ids::FILTER_BAR, |ui| {
                ui.horizontal(|ui| filter_toggles(ui, state));
            });
            ui.separator();
            ui.label(tf(
                keys::LABEL_SELECTED_COUNT,
                &[&state.selection.len().to_string()],
            ));
            let has_selection = !state.selection.is_empty();
            for action in [
                t(keys::BTN_BATCH_UNINSTALL),
                t(keys::BTN_BATCH_FORCE_DELETE),
                t(keys::BTN_REMOVE_ENTRY),
                t(keys::BTN_EXPORT),
            ] {
                ui.add_enabled(has_selection, egui::Button::new(action))
                    .on_disabled_hover_text(t(keys::HINT_BATCH_PENDING));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !state.query_buffer.is_empty() {
                    ui.label(tf(
                        keys::LABEL_SEARCH_MS,
                        &[&format!("{:.1}", state.last_query_ms)],
                    ));
                    ui.separator();
                }
                if !state.status.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(&state.status).weak()).truncate());
                }
            });
        });
    });
}

/// 三个互不冲突的筛选开关（全部 = 两个开关都关，FR-02 规则 4）。
fn filter_toggles(ui: &mut Ui, state: &mut AppState) {
    let traced = state.view.filter().traced_only;
    let recent = state.view.filter().recent_only;
    let all = !traced && !recent;
    if ui
        .selectable_label(all, t(keys::LABEL_FILTER_ALL))
        .clicked()
    {
        state.set_filters(false, false);
    }
    if ui
        .selectable_label(traced, t(keys::LABEL_FILTER_TRACED))
        .clicked()
    {
        state.set_filters(!traced, recent);
    }
    if ui
        .selectable_label(recent, t(keys::LABEL_FILTER_RECENT))
        .clicked()
    {
        state.set_filters(traced, !recent);
    }
}
