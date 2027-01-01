// crates/uninstaller-app/src/ui/detail_panel.rs v0.1.0
//! `app-detail-panel`（T12）：单选展示全部字段，多选展示汇总（FR-03 规则 1）。
//!
//! 字段 id：版本 → `app-version`（选中**应用**的版本），来源键 → `app-source-key`（含复制动作）；
//! 页脚产品版本是 `app-version-footer`，两者不得混用（`docs/UI-UX-SPEC.md` §10）。

use egui::Ui;
use uninstaller_core::types::app::InstalledApp;

use crate::{
    state::{actions::Jump, AppState},
    ui::format,
    ui::format::UNKNOWN,
    ui::ids,
};

/// 绘制右侧详情面板（外框由 `shell` 划分好矩形，这里只铺内容）。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    ui.push_id(ids::APP_DETAIL_PANEL, |ui| {
        ui.add_space(6.0);
        match state.selection.len() {
            0 => empty(ui),
            1 => single(ui, state),
            count => summary(ui, state, count),
        }
    });
}

/// 未选择任何条目。
fn empty(ui: &mut Ui) {
    ui.label("未选择条目");
    ui.label(egui::RichText::new("在左侧列表点选一条应用查看详情").weak());
}

/// 单选：逐字段展示。
fn single(ui: &mut Ui, state: &mut AppState) {
    let Some(app) = state.single_selected() else {
        return;
    };
    let rows = DetailRows::from(app);
    ui.heading(rows.name);
    ui.add_space(4.0);
    field(ui, "版本", &rows.version, Some(ids::APP_VERSION));
    field(ui, "发布者", &rows.publisher, None);
    field(ui, "安装路径", &rows.location, None);
    field(ui, "安装日期", &rows.install_date, None);
    field(ui, "更新日期", &rows.update_date, None);
    field(ui, "大小", &rows.size, None);
    field(ui, "分组", &rows.group, None);
    ui.push_id(ids::APP_SOURCE_KEY, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("来源键").weak());
            ui.label(&rows.source_key);
            if ui.button("复制").clicked() {
                ui.ctx().copy_text(rows.source_key.clone());
                state.status = "已复制来源键".to_string();
            }
        });
    });
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(format!(
            "Traced {} · 最近安装 {}",
            if rows.traced { "是" } else { "否" },
            if rows.recent { "是" } else { "否" }
        ))
        .weak(),
    );
    ui.add_space(6.0);
    jump_row(ui, state);
    if let Some(command) = rows.command {
        ui.add_space(4.0);
        ui.label(egui::RichText::new("卸载命令（脱敏预览）").weak());
        ui.label(egui::RichText::new(command).monospace().small());
    }
}

/// 四项跳转按钮（T13，AC-03-1）：与 Ctrl+R/E/W/G 共用 `actions::Jump`，只读模式按 AC-13-2 置灰。
fn jump_row(ui: &mut Ui, state: &mut AppState) {
    let read_only = state.capabilities.read_only;
    ui.push_id("detail-jump-row", |ui| {
        ui.horizontal_wrapped(|ui| {
            for jump in Jump::ALL {
                let blocked = read_only && jump.blocked_in_read_only();
                let button = ui.add_enabled(!blocked, egui::Button::new(jump.short_label()));
                let button = button.on_hover_text(jump.label());
                if blocked {
                    button.on_disabled_hover_text("只读模式：注册表跳转不可用（D5 方案 A）");
                } else if button.clicked() {
                    let ctx = ui.ctx().clone();
                    crate::state::actions::run(state, &ctx, jump);
                }
            }
        });
    });
}

/// 多选：汇总大小与分组分布。
fn summary(ui: &mut Ui, state: &AppState, count: usize) {
    ui.heading(format!("已选 {count} 项"));
    ui.label(format!(
        "合计大小  {}",
        format::human_size(state.selection_size_bytes())
    ));
    ui.add_space(4.0);
    for (group, group_count) in state.selection_group_counts() {
        ui.label(format!("{}  {group_count} 项", format::group_label(group)));
    }
}

/// 单条目的展示用快照（避免绘制期间与 `AppState` 可变借用冲突）。
struct DetailRows {
    name: String,
    version: String,
    publisher: String,
    location: String,
    install_date: String,
    update_date: String,
    size: String,
    group: String,
    source_key: String,
    traced: bool,
    recent: bool,
    command: Option<String>,
}

impl DetailRows {
    fn from(app: &InstalledApp) -> Self {
        Self {
            name: app.display_name.clone(),
            version: format::version_text(app),
            publisher: app.publisher.clone().unwrap_or_else(|| UNKNOWN.to_string()),
            location: app
                .install_location
                .clone()
                .unwrap_or_else(|| UNKNOWN.to_string()),
            install_date: format::date_text(app.install_date),
            update_date: format::date_text(app.update_date),
            size: format::size_text(app),
            group: format::group_label(app.group).to_string(),
            source_key: app
                .source_keys
                .first()
                .cloned()
                .or_else(|| app.registry_key_path.clone())
                .unwrap_or_else(|| UNKNOWN.to_string()),
            traced: app.traced,
            recent: app.recent_install,
            command: app.uninstall_command_sanitized.clone(),
        }
    }
}

/// 单行字段：`标签  值`（可选 id 便于自动化与无障碍定位）。
fn field(ui: &mut Ui, label: &str, value: &str, id: Option<&str>) {
    let body = |ui: &mut Ui| {
        ui.label(egui::RichText::new(label).weak());
        ui.label(value);
    };
    if let Some(id) = id {
        ui.push_id(id, |ui| ui.horizontal_wrapped(body));
    } else {
        ui.horizontal_wrapped(body);
    }
}
