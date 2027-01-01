// crates/uninstaller-app/src/ui/list/app_list.rs v0.1.1
//! `app-list`（T12）：虚拟滚动行绘制、单/多选与空状态。
//!
//! 行内容严格按 `docs/UI-UX-SPEC.md` §2「列表列规范」：名称 + 大小（`≈` 估算前缀 / `—`）+
//! 安装日期（`YYYY-MM-DD` / `—`）+ Traced 标记（实心 / `·`）。

use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Ui};

use crate::{
    i18n::{keys, t},
    state::{actions::Jump, AppState},
    ui::{format, ids, list::columns, list::row_menu, widgets::virtual_list},
};

/// 名称列左内边距（图标位）。
const NAME_PAD_PX: f32 = 8.0;
/// 单元格文字内边距。
const CELL_PAD_PX: f32 = 6.0;

/// 绘制列表区（表头之下）；滚动与选择都在此处理。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    state.ensure_rows();
    let count = state.visible_len();
    if count == 0 {
        empty_state(ui, state);
        return;
    }
    let row_height = state.config.ui.row_height.clamp(32.0, 56.0);
    let widths = columns::widths(&state.view);
    let additive = ui.input(|input| input.modifiers.ctrl || input.modifiers.shift);
    let read_only = state.capabilities.read_only;
    let mut hit: Option<String> = None;
    let mut jump: Option<(String, Jump)> = None;

    {
        let view = &*state;
        virtual_list::show_rows(ui, row_height, count, |ui, index| {
            let Some(app) = view.app_at(index) else {
                return;
            };
            let texts = [
                app.display_name.clone(),
                format::size_text(app),
                format::date_text(app.install_date),
                format::traced_text(app).to_string(),
            ];
            let selected = view.is_selected(&app.id);
            let (clicked, response) = paint_row(ui, row_height, widths, selected, &texts);
            // 右键菜单：四项跳转（AC-03-1），未点击时菜单每帧复查一次开合状态。
            let mut picked = None;
            response.context_menu(|ui| picked = row_menu::show(ui, read_only));
            if clicked || response.secondary_clicked() {
                hit = Some(app.id.clone());
            }
            if let Some(action) = picked {
                jump = Some((app.id.clone(), action));
            }
        });
    }

    if let Some((id, action)) = jump {
        state.select(&id, false);
        let ctx = ui.ctx().clone();
        crate::state::actions::run(state, &ctx, action);
    } else if let Some(id) = hit {
        state.select(&id, additive);
    }
}

/// 绘制单行，返回（是否被左键点击, 行命中区域响应）。
fn paint_row(
    ui: &mut Ui,
    height: f32,
    widths: [f32; 4],
    selected: bool,
    texts: &[String; 4],
) -> (bool, egui::Response) {
    let width = ui.available_width().max(widths.iter().sum());
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let visuals = ui.visuals().clone();
    let background = if selected {
        visuals.selection.bg_fill.gamma_multiply(0.12)
    } else if response.hovered() {
        visuals.widgets.hovered.bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 0.0, background);
    if selected {
        ui.painter().rect_filled(
            Rect::from_min_size(rect.left_top(), vec2(2.0, rect.height())),
            0.0,
            visuals.selection.stroke.color,
        );
    }

    let font = FontId::proportional(14.0);
    let color = if selected {
        visuals.strong_text_color()
    } else {
        visuals.text_color()
    };
    let mut left = rect.left();
    for (index, width) in widths.iter().enumerate() {
        let cell = Rect::from_min_size(pos2(left, rect.top()), vec2(*width, rect.height()));
        let pad = if index == 0 {
            NAME_PAD_PX + 16.0
        } else {
            CELL_PAD_PX
        };
        ui.painter()
            .with_clip_rect(cell.shrink2(vec2(pad, 0.0)).intersect(rect))
            .text(
                pos2(cell.left() + pad, rect.center().y),
                Align2::LEFT_CENTER,
                &texts[index],
                font.clone(),
                color,
            );
        if index == 0 {
            // 图标位（真实图标缓存见 T13）：先画 16px 占位块，保证列表对齐稳定。
            let icon = Rect::from_min_size(
                pos2(cell.left() + NAME_PAD_PX, rect.center().y - 8.0),
                vec2(16.0, 16.0),
            );
            ui.painter()
                .rect_filled(icon, 3.0, visuals.widgets.inactive.bg_fill);
        }
        left += *width;
    }

    let label = texts[0].clone();
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::ListItem, true, selected, label.clone())
    });
    let clicked = response.clicked();
    if !texts[0].is_empty() {
        response.clone().on_hover_text(&texts[0]);
    }
    (clicked, response)
}

/// 空状态：搜索词造成时给「清空搜索」，分组本就为空时给「刷新」。
fn empty_state(ui: &mut Ui, state: &mut AppState) {
    ui.push_id(ids::APP_LIST, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.25);
            if state.empty_by_query() {
                ui.label(t(keys::LABEL_EMPTY_NO_MATCH));
                if ui.button(t(keys::BTN_CLEAR_SEARCH_SHORT)).clicked() {
                    state.clear_query();
                }
            } else {
                ui.label(t(keys::LABEL_EMPTY_GROUP));
                if ui.button(t(keys::BTN_REFRESH)).clicked() {
                    state.refresh();
                }
            }
        });
    });
}
