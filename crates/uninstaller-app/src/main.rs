// crates/uninstaller-app/src/main.rs v0.1.0
//! `rust-uninstaller` 可执行入口（M1 骨架）。
//!
//! 职责边界（docs/ARCHITECTURE.md §4.2）：
//! - 本文件只做最小启动骨架：读取编译期注入的版本/build 号并启动 eframe 窗口；
//! - CLI、单实例、`DbActor`、扫描桥与完整 UI（T12~T14）在后续任务接入
//!   `src/cli.rs`、`src/single_instance.rs`、`src/state/db_actor.rs`、`src/ui/*`；
//! - 版本号唯一展示位是页脚（`app-version`），此处窗口标题仅展示应用名与版本号文本。

// 构建期注入（crates/uninstaller-app/build.rs：只注入、不回写仓库文件）
const APP_VERSION: &str = env!("APP_VERSION");
const APP_BUILD_ID: &str = env!("APP_BUILD_ID");

/// 页脚版本文本：`V<语义版本>· build <10 位编号>`（docs/ARCHITECTURE.md 页脚规范）。
fn version_footer_text() -> String {
    format!("V{APP_VERSION}\u{00B7} build {APP_BUILD_ID}")
}

/// 最小 eframe 应用：居中显示应用名与版本，证明工作区与渲染栈可启动。
struct SkeletonApp {
    title: String,
    footer: String,
}

impl eframe::App for SkeletonApp {
    /// eframe 0.38 的根视图入口：直接绘制到根 `Ui`（无需再包 `CentralPanel`）。
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.35);
            ui.heading(&self.title);
            ui.label(&self.footer);
        });
    }
}

fn main() -> eframe::Result<()> {
    let footer = version_footer_text();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([880.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "rust-uninstaller",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(SkeletonApp {
                title: "rust-uninstaller".to_string(),
                footer,
            }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::{version_footer_text, APP_BUILD_ID, APP_VERSION};

    #[test]
    fn footer_follows_version_build_format() {
        let footer = version_footer_text();
        assert_eq!(
            footer,
            format!("V{APP_VERSION}\u{00B7} build {APP_BUILD_ID}")
        );
        assert_eq!(APP_BUILD_ID.len(), 10, "build 号应为 yymmddhhmm 十位数字");
        assert!(APP_BUILD_ID.bytes().all(|b| b.is_ascii_digit()));
    }
}
