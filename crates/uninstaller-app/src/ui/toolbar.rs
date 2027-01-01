// crates/uninstaller-app/src/ui/toolbar.rs v0.1.1
//! `toolbar-container`（T12）：搜索框、筛选/排序下拉、卸载/强制删除/刷新动作。
//!
//! 口径：卸载与强制删除依赖卸载向导（T13），此处按可用性禁用并给 hover 说明，
//! 不伪造动作；刷新与搜索为真实可用路径。

use egui::{ComboBox, TextEdit, Ui};
use uninstaller_core::types::config_view::{SortDirection, SortField};

use crate::{
    i18n::{keys, t},
    state::AppState,
    ui::ids,
};

/// 搜索框默认宽度（逻辑像素）。
const SEARCH_WIDTH: f32 = 320.0;

/// 绘制顶部工具栏。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.push_id(ids::TOOLBAR_CONTAINER, |ui| {
        ui.horizontal(|ui| {
            search_box(ui, state);
            filter_combo(ui, state);
            sort_combo(ui, state);
            ui.separator();
            ui.add_enabled(false, egui::Button::new(t(keys::BTN_UNINSTALL)))
                .on_disabled_hover_text(t(keys::HINT_UNINSTALL_PENDING));
            ui.add_enabled(false, egui::Button::new(t(keys::BTN_FORCE_DELETE)))
                .on_disabled_hover_text(t(keys::HINT_FORCE_DELETE_PENDING));
            if ui
                .button(t(keys::BTN_REFRESH))
                .on_hover_text(t(keys::HINT_REFRESH))
                .clicked()
            {
                state.refresh();
            }
        });
    });
}

/// 搜索框：输入即过滤（AC-02-1），右侧清除按钮与 Esc 同一动作。
fn search_box(ui: &mut Ui, state: &mut AppState) {
    let search_id = ui.make_persistent_id(ids::SEARCH_BOX);
    if state.focus_search {
        ui.memory_mut(|memory| memory.request_focus(search_id));
        state.focus_search = false;
    }
    let mut buffer = state.query_buffer.clone();
    let response = ui.add(
        TextEdit::singleline(&mut buffer)
            .id(search_id)
            .hint_text(t(keys::HINT_SEARCH_BOX))
            .desired_width(SEARCH_WIDTH),
    );
    if response.changed() {
        state.set_query(&buffer);
    }
    let has_query = !state.query_buffer.is_empty();
    if ui
        .add_enabled(has_query, egui::Button::new("\u{2715}"))
        .on_hover_text(t(keys::HINT_CLEAR_SEARCH))
        .clicked()
    {
        state.clear_query();
        ui.memory_mut(|memory| memory.surrender_focus(search_id));
    }
}

/// 筛选下拉：全部（默认）/ Traced / 最近安装（三者互斥选择，语义见 FR-02 规则 4）。
fn filter_combo(ui: &mut Ui, state: &mut AppState) {
    let filter = state.view.filter();
    let current = match (filter.traced_only, filter.recent_only) {
        (true, true) => t(keys::LABEL_FILTER_TRACED_RECENT),
        (true, false) => t(keys::LABEL_FILTER_TRACED),
        (false, true) => t(keys::LABEL_FILTER_RECENT),
        (false, false) => t(keys::LABEL_FILTER_ALL),
    };
    let mut choice = current;
    let combo = ComboBox::from_id_salt("filter-combo")
        .selected_text(choice)
        .show_ui(ui, |ui| {
            for option in [
                t(keys::LABEL_FILTER_ALL),
                t(keys::LABEL_FILTER_TRACED),
                t(keys::LABEL_FILTER_RECENT),
            ] {
                if ui.selectable_value(&mut choice, option, option).clicked() {
                    state.set_filters(
                        option == t(keys::LABEL_FILTER_TRACED),
                        option == t(keys::LABEL_FILTER_RECENT),
                    );
                }
            }
        });
    // ComboBox 不自动带可访问名（kittest 无障碍检查会报缺名），显式补「筛选」。
    combo.response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::ComboBox, true, t(keys::LABEL_FILTER))
    });
}

/// 排序下拉：字段切换保留当前方向（与表头点击互补）。
fn sort_combo(ui: &mut Ui, state: &mut AppState) {
    let sort = state.view.sort();
    let current = sort_label(sort.field);
    let combo = ComboBox::from_id_salt("sort-combo")
        .selected_text(current)
        .show_ui(ui, |ui| {
            for field in [
                SortField::Name,
                SortField::Size,
                SortField::InstallDate,
                SortField::UpdateDate,
            ] {
                if ui
                    .selectable_label(sort.field == field, sort_label(field))
                    .clicked()
                {
                    state
                        .view
                        .set_sort(uninstaller_core::types::config_view::SortState {
                            field,
                            direction: sort.direction,
                        });
                    state.view.persist_into(&mut state.config);
                    state.rows_dirty = true;
                }
            }
            ui.separator();
            let flipped = match sort.direction {
                SortDirection::Ascending => SortDirection::Descending,
                SortDirection::Descending => SortDirection::Ascending,
            };
            if ui
                .button(match flipped {
                    SortDirection::Ascending => t(keys::LABEL_SORT_ASCENDING),
                    SortDirection::Descending => t(keys::LABEL_SORT_DESCENDING),
                })
                .clicked()
            {
                state
                    .view
                    .set_sort(uninstaller_core::types::config_view::SortState {
                        field: sort.field,
                        direction: flipped,
                    });
                state.view.persist_into(&mut state.config);
                state.rows_dirty = true;
            }
        });
    combo
        .response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, t(keys::LABEL_SORT)));
}

/// 排序字段的文案（键口径见 `docs/ARCHITECTURE.md` §15.6）。
fn sort_label(field: SortField) -> &'static str {
    match field {
        SortField::Name => t(keys::LABEL_SORT_NAME),
        SortField::Size => t(keys::LABEL_FIELD_SIZE),
        SortField::InstallDate => t(keys::LABEL_FIELD_INSTALL_DATE),
        SortField::UpdateDate => t(keys::LABEL_FIELD_UPDATE_DATE),
    }
}
