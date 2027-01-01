// crates/uninstaller-app/src/ui/gl_error.rs v0.1.0
//! 渲染不可用（OpenGL < 2.0）的**独立错误界面**（T15，`docs/UI-UX-SPEC.md` §5.1）。
//!
//! 判定在 `app` 首帧完成；命中后本界面**独占**窗口（不进入主界面、不白屏、不静默退出），
//! 给出三项建议并提供「保存日志」把 `GL_VERSION` 与运行环境写到 `<data_root>/logs/`。

use std::path::Path;

use egui::Ui;

use crate::i18n::{keys, t, tf};

/// 错误界面的容器 id（不在 `docs/UI-UX-SPEC.md` §10 的 33 个语义 id 表内，故不登记 `ids::ALL`）。
const GL_ERROR_SCREEN: &str = "gl-error-screen";

/// 渲染不可用的现场信息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlFailure {
    /// `glGetString(GL_VERSION)` 原文。
    pub version: String,
    /// 解析出的主/次版本（无法解析时为 `None`）。
    pub parsed: Option<(u32, u32)>,
}

impl GlFailure {
    /// 由版本字符串构造（解析失败也照实记录，便于排障）。
    #[must_use]
    pub fn new(version: impl Into<String>) -> Self {
        let version = version.into();
        let parsed = uninstaller_platform::gl::parse_gl_version(&version);
        Self { version, parsed }
    }

    /// 是否需要进入独立错误界面：解析失败或主版本 < 2 都算不可用（不静默放过）。
    #[must_use]
    pub fn is_unsupported(&self) -> bool {
        match self.parsed {
            Some((major, minor)) => !uninstaller_platform::gl::supports_required(major, minor),
            None => true,
        }
    }

    /// 展示用版本文本（解析失败时退回占位文案）。
    #[must_use]
    pub fn version_text(&self) -> String {
        if self.version.trim().is_empty() {
            t(keys::LABEL_GL_VERSION_UNKNOWN).to_string()
        } else {
            self.version.clone()
        }
    }
}

/// 绘制独立错误界面（独占窗口内容，文案整体垂直居中）。
pub fn show(ui: &mut Ui, failure: &GlFailure, data_root: &Path, status: &mut String) {
    ui.push_id(GL_ERROR_SCREEN, |ui| {
        ui.add_space((ui.available_height() * 0.5 - 130.0).max(24.0));
        ui.vertical_centered(|ui| {
            ui.heading(
                egui::RichText::new(t(keys::DIALOG_GL_TITLE)).color(ui.visuals().error_fg_color),
            );
            ui.add_space(16.0);
            ui.label(tf(keys::DIALOG_GL_REASON, &[&failure.version_text()]));
            ui.add_space(16.0);
            for key in [
                keys::DIALOG_GL_SUGGEST_DRIVER,
                keys::DIALOG_GL_SUGGEST_SESSION,
                keys::DIALOG_GL_SUGGEST_CLI,
            ] {
                ui.label(t(key));
                ui.add_space(4.0);
            }
            ui.add_space(18.0);
            if ui.button(t(keys::BTN_SAVE_LOG)).clicked() {
                *status = save_log(failure, data_root);
            }
            ui.add_space(8.0);
            ui.label(egui::RichText::new(t(keys::DIALOG_GL_LOG_HINT)).weak());
            if !status.is_empty() {
                ui.add_space(8.0);
                ui.label(status.clone());
            }
        });
    });
}

/// 把版本信息与运行环境写到 `<data_root>/logs/gl-error.log`（失败只回文案，不 panic）。
fn save_log(failure: &GlFailure, data_root: &Path) -> String {
    let dir = data_root.join("logs");
    let path = dir.join("gl-error.log");
    let body = format!(
        "rust-uninstaller {} (build {})\nGL_VERSION: {}\nparsed: {:?}\n",
        crate::version::APP_VERSION,
        crate::version::APP_BUILD_ID,
        failure.version_text(),
        failure.parsed
    );
    let result = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, body));
    match result {
        Ok(()) => tf(keys::STATUS_LOG_SAVED, &[&path.display().to_string()]),
        Err(error) => tf(keys::STATUS_LOG_SAVE_FAILED, &[&error.to_string()]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gl_1_1_is_unsupported_and_4_6_is_fine() {
        assert!(GlFailure::new("1.1.0").is_unsupported(), "GL 1.1 不可用");
        assert!(!GlFailure::new("4.6.0 NVIDIA 512.15").is_unsupported());
    }

    #[test]
    fn unparsable_version_is_treated_as_unsupported() {
        let failure = GlFailure::new("");
        assert!(failure.is_unsupported(), "取不到版本不得静默放过");
        assert_eq!(failure.version_text(), t(keys::LABEL_GL_VERSION_UNKNOWN));
    }

    #[test]
    fn save_log_writes_version_and_returns_path() {
        let root = std::env::temp_dir().join(format!("ru-gl-log-{}", std::process::id()));
        let status = save_log(&GlFailure::new("1.1.0"), &root);
        let path = root.join("logs").join("gl-error.log");
        let body = std::fs::read_to_string(&path).expect("日志应写盘");
        assert!(
            body.contains("GL_VERSION: 1.1.0"),
            "应记录原始版本串：{body}"
        );
        assert!(status.contains("gl-error.log"), "应回提示路径：{status}");
        let removed = std::fs::remove_dir_all(&root);
        assert!(removed.is_ok(), "清理临时目录失败");
    }
}
