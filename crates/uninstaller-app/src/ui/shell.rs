// crates/uninstaller-app/src/ui/shell.rs v0.1.1
//! `app-shell`（T12）：菜单栏 → 权限横幅 → 工具栏 → 列表区（筛选 + 表头 + 列表）→ 详情面板
//! → 分组切换 → 状态栏；并统一处理全局快捷键（F5 / Esc / Ctrl+F / Ctrl+A）。
//!
//! 布局顺序严格对齐 `docs/UI-UX-SPEC.md` §2 的 ASCII 图。
//! 分区用显式 `Rect` + `scope_builder` 摆放：eframe 0.38 的 `App::ui` 只给根 `Ui`，
//! 嵌套 side panel 不会收缩父 `Ui` 的可用矩形，逐个 `Panel` 会互相覆盖。

use egui::{Key, Modifiers, Ui};

use crate::{state::AppState, ui::ids};

use super::list::{app_list, columns};

/// 底部单行页脚高度。
const FOOTER_HEIGHT: f32 = 28.0;
/// 列表区与详情面板之间的间隔。
const GUTTER: f32 = 6.0;

/// 绘制整个主视图。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.push_id(ids::APP_SHELL, |ui| {
        shortcuts(ui, state);
        menu_bar(ui, state);
        super::banner::show(ui, state);
        super::toolbar::show(ui, state);
        ui.separator();

        // 剩余区域：左列表 + 右详情（底部单行页脚由下面的 bottom 面板占位）
        let area = ui.available_rect_before_wrap();
        let body = egui::Rect::from_min_max(
            area.min,
            egui::pos2(area.right(), area.bottom() - FOOTER_HEIGHT - GUTTER / 2.0),
        );
        let footer = egui::Rect::from_min_max(
            egui::pos2(area.left(), body.bottom() + GUTTER / 2.0),
            area.max,
        );
        let detail_width = state
            .config
            .window
            .detail_panel_px
            .clamp(240.0, (body.width() * 0.5).max(240.0));
        let detail = egui::Rect::from_min_max(
            egui::pos2(body.right() - detail_width, body.top()),
            body.max,
        );
        let list = egui::Rect::from_min_max(
            body.min,
            egui::pos2(detail.left() - GUTTER, body.bottom()),
        );

        let top_down = egui::Layout::top_down(egui::Align::Min);
        ui.scope_builder(egui::UiBuilder::new().max_rect(list).layout(top_down), |ui| {
            super::filter_bar::show(ui, state);
            ui.push_id(ids::SORT_HEADER, |ui| columns::show(ui, state));
            app_list::show(ui, state);
        });
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(detail).layout(top_down),
            |ui| super::detail_panel::show(ui, state),
        );

        // 页脚用 Area 固定在窗口底部：绝对定位、独立图层，不受根 Ui 游标与裁剪影响。
        egui::Area::new(egui::Id::new("footer-area"))
            .fixed_pos(footer.min)
            .order(egui::Order::Middle)
            .show(ui.ctx(), |ui| {
                ui.set_width(footer.width());
                let fill = ui.visuals().panel_fill;
                egui::Frame::default()
                    .fill(fill)
                    .inner_margin(egui::Margin::symmetric(0, 2))
                    .show(ui, |ui| {
                        super::group_switcher::show(ui, state);
                        super::status_bar::show(ui, state);
                    });
            });

        about_dialog(ui, state);
    });
}

/// 全局快捷键（对话框优先：Esc 先关「关于」再清空搜索）。
fn shortcuts(ui: &mut Ui, state: &mut AppState) {
    let ctx = ui.ctx().clone();
    if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) {
        if state.show_about {
            state.show_about = false;
        } else if state.clear_query() {
            state.status = "已清空搜索".to_string();
        }
    }
    if ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::F5)) {
        state.refresh();
    }
    if ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F)) {
        state.focus_search = true;
    }
    let focused = ctx.memory(|memory| memory.focused().is_some());
    if !focused && ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::A)) {
        state.ensure_rows();
        state.select_all_visible();
    }
}

/// 顶部菜单栏（文件/操作/视图/工具/帮助）。
fn menu_bar(ui: &mut Ui, state: &mut AppState) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("文件", |ui| {
            if ui.button("刷新（F5）").clicked() {
                state.refresh();
                ui.close();
            }
            ui.separator();
            if ui.button("退出").clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button("操作", |ui| {
            ui.add_enabled(false, egui::Button::new("卸载…"));
            ui.add_enabled(false, egui::Button::new("强制删除…"));
            ui.add_enabled(false, egui::Button::new("移除条目"));
        });
        ui.menu_button("视图", |ui| {
            ui.add_enabled(false, egui::Button::new("启动项视图"));
            ui.separator();
            if ui.button("清空搜索（Esc）").clicked() {
                state.clear_query();
                ui.close();
            }
        });
        ui.menu_button("工具", |ui| {
            ui.add_enabled(false, egui::Button::new("安装追踪…"));
            ui.add_enabled(false, egui::Button::new("日志查看器…"));
            ui.add_enabled(false, egui::Button::new("偏好设置…"));
        });
        ui.menu_button("帮助", |ui| {
            if ui.button("关于").clicked() {
                state.show_about = true;
                ui.close();
            }
        });
    });
}

/// 「关于」窗口：产品版本与 build 分开展示，避免与页脚 `app-version-footer` 文本重复。
fn about_dialog(ui: &mut Ui, state: &mut AppState) {
    let mut open = state.show_about;
    egui::Window::new("关于 rust-uninstaller")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.label("rust-uninstaller：Windows 软件卸载与残留清理工具");
            ui.label(format!("版本 {}", crate::version::APP_VERSION));
            ui.label(format!("build {}", crate::version::APP_BUILD_ID));
            ui.label(egui::RichText::new("M1 骨架 · T12 列表视图").weak());
        });
    state.show_about = open;
}
