// crates/uninstaller-app/src/ui/list/columns.rs v0.1.1
//! `sort-header`（T12）：四列表头、点击切换升降序、拖动分界线持久化列宽（AC-02-3）。
//!
//! 列宽口径：四列固定像素宽（来自 `AppConfig.columns`），拖动某条分界线时与**右侧相邻列**
//! 交换宽度，总宽不变——这样拖动结果只依赖用户操作，不受窗口宽度波动影响。

use egui::{pos2, vec2, Align2, Color32, CursorIcon, FontId, Rect, Sense, Ui};
use uninstaller_core::search::{ColumnKind, ListView, MIN_COLUMN_PX};
use uninstaller_core::types::config_view::{SortDirection, SortField};

use crate::{state::AppState, ui::ids};

/// 表头高度。
pub const HEADER_HEIGHT: f32 = 30.0;
/// 分界线可抓取宽度（逻辑像素）。
const HANDLE_GRAB_PX: f32 = 6.0;

/// 表头列顺序（`docs/UI-UX-SPEC.md` §2「列表列规范」）。
pub const COLUMNS: [ColumnKind; 4] = [
    ColumnKind::Name,
    ColumnKind::Size,
    ColumnKind::Installed,
    ColumnKind::Traced,
];

/// 列标题文案。
#[must_use]
pub fn label(kind: ColumnKind) -> &'static str {
    use crate::i18n::{keys, t};
    match kind {
        ColumnKind::Name => t(keys::LABEL_COLUMN_NAME),
        ColumnKind::Size => t(keys::LABEL_COLUMN_SIZE),
        ColumnKind::Installed => t(keys::LABEL_COLUMN_INSTALLED),
        ColumnKind::Traced => t(keys::LABEL_COLUMN_TRACED),
    }
}

/// 可排序列对应的排序字段（Traced 列不参与排序）。
#[must_use]
pub fn sort_field(kind: ColumnKind) -> Option<SortField> {
    match kind {
        ColumnKind::Name => Some(SortField::Name),
        ColumnKind::Size => Some(SortField::Size),
        ColumnKind::Installed => Some(SortField::InstallDate),
        ColumnKind::Traced => None,
    }
}

/// 当前列宽（像素）。
#[must_use]
pub fn widths(view: &ListView) -> [f32; 4] {
    let columns = view.columns();
    [
        columns.name_px,
        columns.size_px,
        columns.installed_px,
        columns.traced_px,
    ]
}

/// 绘制表头并处理排序点击与列宽拖动。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    let available = ui.available_width().max(MIN_COLUMN_PX);
    let (rect, _) = ui.allocate_exact_size(vec2(available, HEADER_HEIGHT), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, ui.visuals().faint_bg_color);
    let font = FontId::proportional(13.0);
    let color = ui.visuals().weak_text_color();

    let col_widths = widths(&state.view);
    let sort = state.view.sort();
    let header_id = ui.make_persistent_id(ids::SORT_HEADER);
    let mut left = rect.left();
    let mut pending: Option<(ColumnKind, f32)> = None;

    for (index, kind) in COLUMNS.iter().enumerate() {
        let width = col_widths[index];
        let cell = Rect::from_min_size(
            pos2(left, rect.top()),
            vec2(width.min(rect.right() - left).max(0.0), rect.height()),
        );
        let mut text = label(*kind).to_string();
        if let Some(field) = sort_field(*kind) {
            if sort.field == field {
                text.push_str(match sort.direction {
                    SortDirection::Ascending => " \u{25B2}",
                    SortDirection::Descending => " \u{25BC}",
                });
            }
            let response = ui.interact(cell, header_id.with(index), Sense::click());
            let info = text.clone();
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, info.clone()));
            if response.clicked() {
                state.toggle_sort(field);
            }
            if response.hovered() {
                ui.painter()
                    .rect_filled(cell, 0.0, ui.visuals().widgets.hovered.bg_fill);
            }
        } else {
            ui.painter().rect_filled(cell, 0.0, Color32::TRANSPARENT);
        }
        ui.painter().text(
            cell.left_center() + vec2(8.0, 0.0),
            Align2::LEFT_CENTER,
            text,
            font.clone(),
            color,
        );

        if index + 1 < COLUMNS.len() {
            let x = cell.right();
            let handle = Rect::from_min_max(
                pos2(x - HANDLE_GRAB_PX / 2.0, rect.top()),
                pos2(x + HANDLE_GRAB_PX / 2.0, rect.bottom()),
            );
            let drag = ui
                .interact(handle, header_id.with(("drag", index)), Sense::drag())
                .on_hover_cursor(CursorIcon::ResizeHorizontal);
            if drag.dragged() {
                let delta = ui.input(|input| input.pointer.delta().x);
                if delta != 0.0 {
                    pending = Some((*kind, width + delta));
                }
            }
        }
        left += width;
    }

    if let Some((kind, requested)) = pending {
        // 与右侧相邻列交换宽度，保持总宽不变（两者都不低于下限）。
        let current = widths(&state.view);
        let index = index_of(kind);
        let next = (index + 1).min(COLUMNS.len() - 1);
        let neighbour = COLUMNS[next];
        let total = current[index] + current[next];
        let applied = requested.clamp(MIN_COLUMN_PX, total - MIN_COLUMN_PX);
        state.set_column_px(kind, applied);
        state.set_column_px(neighbour, total - applied);
    }
}

/// 列在 [`COLUMNS`] 中的下标。
fn index_of(kind: ColumnKind) -> usize {
    COLUMNS
        .iter()
        .position(|candidate| *candidate == kind)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sortable_columns_map_to_fields() {
        assert_eq!(sort_field(ColumnKind::Name), Some(SortField::Name));
        assert_eq!(
            sort_field(ColumnKind::Installed),
            Some(SortField::InstallDate)
        );
        assert_eq!(sort_field(ColumnKind::Traced), None);
    }

    #[test]
    fn default_widths_match_spec() {
        let view = ListView::new(uninstaller_core::types::group::AppGroup::Apps);
        assert_eq!(widths(&view), [320.0, 110.0, 130.0, 72.0]);
        assert_eq!(widths(&view).iter().sum::<f32>(), 632.0);
        assert_eq!(HEADER_HEIGHT, 30.0);
    }
}
