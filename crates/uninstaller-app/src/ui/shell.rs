// crates/uninstaller-app/src/ui/shell.rs v0.1.0
//! `app-shell`（T12）：菜单栏 → 权限横幅 → 工具栏 → 列表区（筛选 + 表头 + 列表）→ 详情面板
//! → 分组切换 → 状态栏；并统一处理全局快捷键（F5 / Esc / Ctrl+F / Ctrl+A）。
//!
//! 布局顺序严格对齐 `docs/UI-UX-SPEC.md` §2 的 ASCII 图。

use egui::{Key, Modifiers, Ui};

use crate::{state::AppState, ui::ids};

use super::list::{app_list, columns};

/// 底部两行区域固定高度：分组切换 24px + 间隔 4px + 状态栏 24px。
const FOOTER_HEIGHT: f32 = 52.0;

/// 绘制整个主视图。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.push_id(ids::APP_SHELL, |ui| {
        shortcuts(ui, state);
        menu_bar(ui, state);
        super::banner::show(ui, state);

        egui::Panel::top("toolbar-panel").show(ui, |ui| {
            super::toolbar::show(ui, state);
        });
        // 底部：分组切换 + 状态栏两行。行位置按显式 rect 摆放，不依赖面板内部布局方向。
        // 底部：分组切换 + 状态栏。bottom 面板内部为自下而上布局，先放状态栏（最底部），再放分组切换（其上方）。
        egui::Panel::bottom("footer-panel").show(ui, |ui| {
            ui.vertical(|ui| {
                super::group_switcher::show(ui, state);
                super::status_bar::show(ui, state);
            });
        });
        super::detail_panel::show(ui, state);

        egui::CentralPanel::default().show(ui, |ui| {
            super::filter_bar::show(ui, state);
            ui.push_id(ids::SORT_HEADER, |ui| columns::show(ui, state));
            app_list::show(ui, state);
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
