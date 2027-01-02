// crates/uninstaller-app/src/app.rs v0.1.0
//! eframe 应用对象（T12）：持有 `AppState`，把每帧交给 `ui::show`。
//!
//! kittest 通过 `Harness::builder().build_eframe(UiApp::new)` 复用同一对象，
//! 因此界面逻辑有且只有一条渲染路径。

use std::path::PathBuf;
use std::time::Duration;

use uninstaller_core::provider::PlatformProvider;
use uninstaller_platform::WindowsProvider;

use crate::{
    i18n::{keys, t, tf},
    state::{load_config, save_config, AppState, BgScan, DbHandle, DbNote},
    ui,
};

/// 主应用。
pub struct UiApp {
    /// 全部界面状态。
    pub state: AppState,
    /// 数据根（`config.json` 与图标缓存所在目录）。
    pub data_root: PathBuf,
    /// 渲染不可用现场（`GL_VERSION < 2.0` 或取不到版本时非空，界面切到独立错误页）。
    pub gl_failure: Option<ui::gl_error::GlFailure>,
    /// 是否已完成首帧 GL 检查（只查一次）。
    gl_checked: bool,
    /// 后台扫描句柄（首帧起，完成后清空）。
    bg: Option<BgScan>,
}

impl UiApp {
    /// 生产入口：读取配置与平台能力并构造首帧状态（首帧自动扫描真实数据源）。
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::fonts::install(&cc.egui_ctx);
        let provider = WindowsProvider::new();
        let data_root = provider.data_root().clone();
        let (config, warning) = load_config(&data_root);
        let mut state = AppState::new(config, provider.capabilities());
        if let Some(warning) = warning {
            state.status = warning;
        }
        state.scan_on_start = true;
        // 冷启动首屏：缓存命中先画行，全量扫描移到后台线程（TC-PERF-001）。
        let _ = std::fs::create_dir_all(&data_root);
        let (db, note) = DbHandle::spawn_with_note(&data_root.join("apps_cache.db"));
        state.attach_cache(db);
        if let Some(note) = note {
            // TC-DB-003 / TC-DB-002：库文件来自更新版本 → 停用缓存；迁移失败 → 只读降级。
            state.status = match note {
                DbNote::VersionNewer => t(keys::STATUS_CACHE_VERSION_NEWER).to_string(),
                DbNote::MigrationFailed => {
                    tf(keys::STATUS_DB_MIGRATION_FAILED, &["请导出日志后反馈"])
                }
                DbNote::Busy => t(keys::STATUS_CACHE_VERSION_NEWER).to_string(),
            };
        }
        if let Some(apps) = state.db.as_ref().and_then(DbHandle::load_cached) {
            // TC-DB-009：`scanned_at` 超 7 天或为空即丢弃缓存，只走全量扫描。
            let now_sec = provider.clock().now_utc() / 1000;
            let count = state.prime_from_cache_if_usable(apps, now_sec);
            if count > 0 {
                state.status = tf(keys::STATUS_CACHE_LOADED, &[&count.to_string()]);
                tracing::info!(count, "首屏使用 apps_cache 命中");
            }
        }
        Self {
            state,
            data_root,
            gl_failure: None,
            gl_checked: false,
            bg: None,
        }
    }

    /// 离线入口（测试/夹具）：不访问注册表。
    #[cfg(test)]
    #[must_use]
    pub fn offline(apps: Vec<uninstaller_core::types::app::InstalledApp>) -> Self {
        Self {
            state: AppState::with_apps(apps),
            data_root: std::env::temp_dir().join("ru-offline"),
            gl_failure: None,
            gl_checked: true,
            bg: None,
        }
    }

    /// 首帧读 `GL_VERSION` 并判定（`docs/ARCHITECTURE.md` §6 的 OpenGL 行：启动早期解析主版本）。
    ///
    /// debug 构建可用环境变量 `RU_FORCE_GL_VERSION` 伪造版本串，用于人工复核错误界面。
    fn check_gl(&mut self, frame: &eframe::Frame) {
        self.gl_checked = true;
        #[cfg(debug_assertions)]
        let forced = std::env::var("RU_FORCE_GL_VERSION").ok();
        #[cfg(not(debug_assertions))]
        let forced: Option<String> = None;
        let version = match forced {
            Some(version) => version,
            None => {
                let Some(gl) = frame.gl() else {
                    return;
                };
                use eframe::glow::HasContext;
                // SAFETY: `gl` 是 eframe 当前帧的 GL 上下文句柄，调用发生在该上下文所在的渲染
                // 线程、上下文必定 current（eframe 保证 `App::ui` 在渲染线程内被调用），且只
                // 读取 `GL_VERSION` 字符串，不改变任何 GL 状态。
                unsafe { gl.get_parameter_string(eframe::glow::VERSION) }
            }
        };
        let failure = ui::gl_error::GlFailure::new(version);
        if failure.is_unsupported() {
            tracing::warn!(
                gl_version = %failure.version_text(),
                "OpenGL 版本不足 2.0，进入渲染不可用错误界面"
            );
            self.gl_failure = Some(failure);
        }
    }
}

impl eframe::App for UiApp {
    /// eframe 0.38 的根视图入口：把根 `Ui` 交给界面层布局。
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if !self.gl_checked {
            self.check_gl(frame);
        }
        if let Some(failure) = self.gl_failure.clone() {
            // 渲染不可用：独占窗口的独立错误界面，不进入主界面（UI-UX-SPEC §5.1）。
            let mut status = self.state.status.clone();
            ui::gl_error::show(ui, &failure, &self.data_root, &mut status);
            self.state.status = status;
            return;
        }
        if self.state.scan_on_start && !self.state.scanned && self.bg.is_none() {
            self.bg = Some(BgScan::start(self.state.config.clone()));
        }
        // TC-DB-006：缓存写回撞上另一实例的写锁（退避重试仍失败）→ 状态栏提示，不崩。
        if let Some(note) = self.state.db.as_ref().and_then(DbHandle::take_note) {
            if note == DbNote::Busy {
                self.state.status = tf(keys::STATUS_DB_BUSY, &["已退避 3 次（50/100/200 ms）"]);
            }
        }
        if let Some(bg) = &self.bg {
            if let Some(outcome) = bg.poll() {
                tracing::info!(
                    cold_start_ms = bg.elapsed_ms(),
                    cache_hit = self.state.cache_hit,
                    "后台扫描完成"
                );
                self.state.apply_outcome(outcome);
                self.bg = None;
            } else {
                ui.ctx().request_repaint_after(Duration::from_millis(100));
            }
        }
        ui::show(ui, &mut self.state);
    }

    /// 退出前落盘配置（AC-02-3：排序字段/方向/列宽重启后保持）。
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.state.view.persist_into(&mut self.state.config);
        if let Err(error) = save_config(&self.data_root, &self.state.config) {
            tracing::warn!(error = %error, "配置落盘失败");
        }
    }
}
