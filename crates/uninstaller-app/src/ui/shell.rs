// crates/uninstaller-app/src/ui/shell.rs v0.1.1
//! `app-shell`（T12）：菜单栏 → 权限横幅 → 工具栏 → 列表区（筛选 + 表头 + 列表）→ 详情面板
//! → 分组切换 → 状态栏；并统一处理全局快捷键（F5 / Esc / Ctrl+F / Ctrl+A）。
//!
//! 布局顺序严格对齐 `docs/UI-UX-SPEC.md` §2 的 ASCII 图。
//! 分区用显式 `Rect` + `scope_builder` 摆放：eframe 0.38 的 `App::ui` 只给根 `Ui`，
//! 嵌套 side panel 不会收缩父 `Ui` 的可用矩形，逐个 `Panel` 会互相覆盖。

use egui::{Key, Modifiers, Ui};

use crate::{i18n::keys, i18n::t, i18n::tf, state::actions::Jump, state::AppState, ui::ids};

use super::list::{app_list, columns};

/// 底部页脚高度（分组切换行 + 状态栏行）。
const FOOTER_HEIGHT: f32 = 52.0;
/// 列表区与详情面板之间的间隔。
const GUTTER: f32 = 6.0;

/// 绘制整个主视图。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    super::theme::apply(ui.ctx());
    ui.push_id(ids::APP_SHELL, |ui| {
        shortcuts(ui, state);
        menu_bar(ui, state);
        super::banner::show(ui, state);
        super::toolbar::show(ui, state);
        ui.separator();

        // 剩余区域：左列表（含页脚行）+ 右详情
        let area = ui.available_rect_before_wrap();
        let body = area;
        let detail_width = state
            .config
            .window
            .detail_panel_px
            .clamp(240.0, (body.width() * 0.5).max(240.0));
        let detail = egui::Rect::from_min_max(
            egui::pos2(body.right() - detail_width, body.top()),
            body.max,
        );
        let list =
            egui::Rect::from_min_max(body.min, egui::pos2(detail.left() - GUTTER, body.bottom()));

        let top_down = egui::Layout::top_down(egui::Align::Min);
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(list).layout(top_down),
            |ui| {
                super::filter_bar::show(ui, state);
                ui.push_id(ids::SORT_HEADER, |ui| columns::show(ui, state));
                // 列表与页脚都用绝对矩形摆放：flow 里的 `allocate_ui_with_layout` 会让父游标按
                // 子 Ui 实际占用推进，逐帧下移，把页脚挤出窗口。
                let bottom = ui.clip_rect().bottom();
                let list_rect = egui::Rect::from_min_max(
                    egui::pos2(ui.max_rect().left(), ui.cursor().top()),
                    egui::pos2(ui.max_rect().right(), bottom - FOOTER_HEIGHT),
                );
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(list_rect).layout(top_down),
                    |ui| app_list::show(ui, state),
                );
                let footer_rect = egui::Rect::from_min_max(
                    egui::pos2(list_rect.left(), bottom - FOOTER_HEIGHT),
                    egui::pos2(list_rect.right(), bottom),
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(footer_rect)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    |ui| {
                        ui.painter().line_segment(
                            [footer_rect.left_top(), footer_rect.right_top()],
                            ui.visuals().widgets.noninteractive.bg_stroke,
                        );
                        super::group_switcher::show(ui, state);
                        let used = ui.cursor().left() - footer_rect.left();
                        ui.add_space((footer_rect.width() - used - 300.0).max(0.0));
                        super::status_bar::show(ui, state);
                    },
                );
                ui.allocate_rect(footer_rect, egui::Sense::hover());
            },
        );
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(detail).layout(top_down),
            |ui| super::detail_panel::show(ui, state),
        );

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
            state.status = t(keys::STATUS_SEARCH_CLEARED).to_string();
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
    // 详情四项跳转（AC-03-1）：列表焦点下触发，无选中时给提示而非静默。
    if !focused {
        let jumps = [
            (Key::R, Jump::Registry),
            (Key::E, Jump::Folder),
            (Key::W, Jump::Website),
            (Key::G, Jump::Google),
        ];
        for (key, jump) in jumps {
            if ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, key)) {
                crate::state::actions::run(state, &ctx, jump);
            }
        }
    }
}

/// 顶部菜单栏（文件/操作/视图/工具/帮助）。
fn menu_bar(ui: &mut Ui, state: &mut AppState) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button(t(keys::MENU_FILE), |ui| {
            if ui.button(t(keys::MENU_REFRESH)).clicked() {
                state.refresh();
                ui.close();
            }
            ui.separator();
            if ui.button(t(keys::MENU_EXIT)).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        ui.menu_button(t(keys::MENU_ACTION), |ui| {
            ui.add_enabled(false, egui::Button::new(t(keys::MENU_UNINSTALL)));
            ui.add_enabled(false, egui::Button::new(t(keys::MENU_FORCE_DELETE)));
            ui.add_enabled(false, egui::Button::new(t(keys::MENU_REMOVE_ENTRY)));
        });
        ui.menu_button(t(keys::MENU_VIEW), |ui| {
            ui.add_enabled(false, egui::Button::new(t(keys::MENU_STARTUP_VIEW)));
            ui.separator();
            if ui.button(t(keys::MENU_CLEAR_SEARCH)).clicked() {
                state.clear_query();
                ui.close();
            }
        });
        ui.menu_button(t(keys::MENU_TOOLS), |ui| {
            ui.add_enabled(false, egui::Button::new(t(keys::MENU_TRACE_INSTALL)));
            ui.add_enabled(false, egui::Button::new(t(keys::MENU_LOG_VIEWER)));
            ui.add_enabled(false, egui::Button::new(t(keys::MENU_PREFERENCES)));
        });
        ui.menu_button(t(keys::MENU_HELP), |ui| {
            if ui.button(t(keys::MENU_ABOUT)).clicked() {
                state.show_about = true;
                ui.close();
            }
        });
    });
}

/// 「关于」窗口：产品版本与 build 分开展示，避免与页脚 `app-version-footer` 文本重复。
fn about_dialog(ui: &mut Ui, state: &mut AppState) {
    let mut open = state.show_about;
    egui::Window::new(t(keys::LABEL_ABOUT_TITLE))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ui.ctx(), |ui| {
            ui.label(t(keys::LABEL_ABOUT_BODY));
            ui.label(tf(
                keys::LABEL_ABOUT_VERSION,
                &[crate::version::APP_VERSION],
            ));
            ui.label(tf(keys::LABEL_ABOUT_BUILD, &[crate::version::APP_BUILD_ID]));
            ui.label(egui::RichText::new(t(keys::LABEL_STAGE)).weak());
        });
    state.show_about = open;
}
