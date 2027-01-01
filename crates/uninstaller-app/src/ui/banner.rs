// crates/uninstaller-app/src/ui/banner.rs v0.1.1
//! `permission-banner` + `startup-elevation-flow`（T13，`docs/UI-UX-SPEC.md` §4.10）。
//!
//! 只在 asInvoker 形态且未提权时出现（`PlatformCapabilities.read_only`）。横幅列出只读清单；
//! 「以管理员身份重新启动」走 `ShellExecuteW(..., "runas", ...)`，用户取消 UAC 时只追加原因、
//! 不弹模态、不循环提权（D5 方案 A / AC-13-3 不静默）。

use egui::Ui;
use uninstaller_platform::shell;

use crate::{state::AppState, ui::ids};

/// 条件渲染权限横幅与提权入口。
pub fn show(ui: &mut Ui, state: &mut AppState) {
    if !state.capabilities.read_only {
        return;
    }
    ui.push_id(ids::PERMISSION_BANNER, |ui| {
        egui::Frame::new()
            .fill(ui.visuals().warn_fg_color.gamma_multiply(0.12))
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(
                            "只读模式：可浏览、搜索、排序、查看详情与导出；卸载、强制删除、批量操作与注册表跳转不可用。",
                        )
                        .color(ui.visuals().warn_fg_color),
                    );
                    ui.push_id(ids::STARTUP_ELEVATION_FLOW, |ui| {
                        if ui.button("以管理员身份重新启动").clicked() {
                            relaunch(state);
                        }
                    });
                });
            });
    });
}

/// 触发提权重启；失败（含用户取消 UAC）只更新状态栏文案。
fn relaunch(state: &mut AppState) {
    let exe = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            state.status = format!("无法定位当前程序，提权已取消：{error}");
            return;
        }
    };
    match shell::relaunch_elevated(&exe, &[]) {
        Ok(()) => {
            state.status = "已请求以管理员身份重新启动，本窗口即将关闭".to_string();
            // 提权进程启动后退出当前实例，避免两个实例同时扫描同一数据根。
            std::process::exit(0);
        }
        Err(error) => {
            state.status = format!(
                "提权未完成（{}）：{}",
                error.code().stable,
                error.code().raw_hex()
            );
            tracing::warn!(code = %error.code().stable, "提权重启失败");
        }
    }
}
