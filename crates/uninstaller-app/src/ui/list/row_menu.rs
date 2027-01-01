// crates/uninstaller-app/src/ui/list/row_menu.rs v0.1.1
//! 列表行右键菜单（T13，AC-03-1）：四项跳转与详情面板按钮、Ctrl+R/E/W/G 共用
//! [`crate::state::actions::Jump`]，只读模式按 AC-13-2 只拦注册表一项。

use egui::Ui;

use crate::{
    i18n::{keys, t},
    state::actions::Jump,
};

/// 绘制菜单内容，返回被点击的跳转动作（未点击返回 `None`）。
pub fn show(ui: &mut Ui, read_only: bool) -> Option<Jump> {
    let mut clicked = None;
    ui.set_min_width(190.0);
    for jump in Jump::ALL {
        let blocked = read_only && jump.blocked_in_read_only();
        let button = ui.add_enabled(!blocked, egui::Button::new(jump.label()));
        if blocked {
            button.on_disabled_hover_text(t(keys::HINT_READ_ONLY_REGISTRY));
        } else if button.clicked() {
            clicked = Some(jump);
            ui.close();
        }
    }
    clicked
}
