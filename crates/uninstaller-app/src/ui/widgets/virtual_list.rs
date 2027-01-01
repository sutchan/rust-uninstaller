// crates/uninstaller-app/src/ui/widgets/virtual_list.rs v0.1.0
//! 虚拟滚动列表（`docs/UI-UX-SPEC.md` §2：`app-list` 行高 40px，仅绘制可视区间）。

use egui::{ScrollArea, Ui};

use super::super::ids;

/// 以固定行高虚拟滚动渲染 `count` 行；每行回调只被可视区间调用。
pub fn show_rows(ui: &mut Ui, row_height: f32, count: usize, mut row: impl FnMut(&mut Ui, usize)) {
    ScrollArea::vertical()
        .id_salt(ids::APP_LIST)
        .auto_shrink([false, false])
        .show_rows(ui, row_height, count, |ui, range| {
            for index in range {
                row(ui, index);
            }
        });
}
