// crates/uninstaller-app/src/state/app_state.rs v0.1.0
//! 界面状态（T12）：条目集合 + 列表视图模型 + 选择集 + 平台能力。
//!
//! 职责边界：本模块只持有状态与纯逻辑派生；扫描在 [`super::scan_bridge`]，
//! 行序列缓存见 [`super::view_cache`]，绘制见 `crate::ui::*`。

use uninstaller_core::provider::PlatformCapabilities;
use uninstaller_core::search::ListView;
use uninstaller_core::types::app::InstalledApp;
use uninstaller_core::types::config::AppConfig;
use uninstaller_core::types::config_view::{SortField, SortState};
use uninstaller_core::types::group::AppGroup;

use crate::version::footer_text;

use super::db_actor::DbHandle;

/// 主视图全部可变状态。
pub struct AppState {
    /// 应用配置（排序/列宽/行高在内存中即时更新，落盘见 T13）。
    pub config: AppConfig,
    /// 列表视图模型（搜索词/筛选/排序/列宽，T11）。
    pub view: ListView,
    /// 当前条目集（扫描结果或测试夹具）。
    pub apps: Vec<InstalledApp>,
    /// 当前可见行在 `apps` 中的下标（由 [`super::view_cache`] 维护）。
    pub visible: Vec<usize>,
    /// 行缓存是否需要重算。
    pub rows_dirty: bool,
    /// 搜索框缓冲（与 `view.query()` 同步）。
    pub query_buffer: String,
    /// 选择集（`InstalledApp.id`，保持点选顺序）。
    pub selection: Vec<String>,
    /// 页脚版本文本（`app-version-footer`）。
    pub footer: String,
    /// 平台能力（只读模式决定权限横幅）。
    pub capabilities: PlatformCapabilities,
    /// 「关于」对话框是否打开。
    pub show_about: bool,
    /// 状态栏提示（刷新结果、复制成功等）。
    pub status: String,
    /// 最近一次搜索到呈现的耗时（毫秒，AC-02-1 UI 侧计时）。
    pub last_query_ms: f64,
    /// 最近一次扫描耗时（毫秒）。
    pub last_scan_ms: f64,
    /// 首帧是否自动扫描真实注册表（kittest 用例置 false）。
    pub scan_on_start: bool,
    /// 是否已扫描过。
    pub scanned: bool,
    /// 下一帧把焦点交给搜索框（Ctrl+F）。
    pub focus_search: bool,
    /// 应用缓存句柄（无 `cache` feature 或数据库不可用时为 `None`）。
    pub db: Option<DbHandle>,
    /// 首屏来自缓存命中（TC-PERF-001 记录用）。
    pub cache_hit: bool,
}

impl AppState {
    /// 生产路径：配置 + 平台能力，首帧自动扫描。
    #[must_use]
    pub fn new(config: AppConfig, capabilities: PlatformCapabilities) -> Self {
        let view = ListView::from_config(&config, AppGroup::Apps);
        Self {
            config,
            view,
            apps: Vec::new(),
            visible: Vec::new(),
            rows_dirty: true,
            query_buffer: String::new(),
            selection: Vec::new(),
            footer: footer_text(),
            capabilities,
            show_about: false,
            status: String::new(),
            last_query_ms: 0.0,
            last_scan_ms: 0.0,
            scan_on_start: true,
            scanned: false,
            focus_search: false,
            db: None,
            cache_hit: false,
        }
    }

    /// 挂上应用缓存句柄（`cache` feature 下由 `app::UiApp::new` 调用）。
    pub fn attach_cache(&mut self, db: Option<DbHandle>) {
        self.db = db;
    }

    /// 首屏用缓存条目先行呈现（随后后台扫描会覆盖）。
    pub fn prime_from_cache(&mut self, apps: Vec<InstalledApp>) -> usize {
        let count = apps.len();
        self.set_apps(apps);
        self.cache_hit = true;
        count
    }

    /// 缓存可用才先行呈现（TC-DB-009）：过期/空集返回 0 且不置 `cache_hit`，
    /// 由调用方走全量扫描；判据统一取 core `scan::cache_is_usable`。
    pub fn prime_from_cache_if_usable(&mut self, apps: Vec<InstalledApp>, now_sec: i64) -> usize {
        if !uninstaller_core::scan::cache_is_usable(&apps, now_sec) {
            return 0;
        }
        self.prime_from_cache(apps)
    }

    /// 离线/测试路径：直接给条目集，不触发真实扫描。
    #[cfg(test)]
    #[must_use]
    pub fn with_apps(apps: Vec<InstalledApp>) -> Self {
        let mut state = Self::new(AppConfig::default(), PlatformCapabilities::default());
        state.scan_on_start = false;
        state.scanned = true;
        state.set_apps(apps);
        state
    }

    /// 替换条目集并清空视图缓存与选择集。
    pub fn set_apps(&mut self, apps: Vec<InstalledApp>) {
        self.apps = apps;
        self.selection.clear();
        self.rows_dirty = true;
    }

    /// 搜索词变更：同步视图模型并标记行缓存失效。
    pub fn set_query(&mut self, raw: &str) {
        self.query_buffer = raw.to_string();
        self.view.set_query(raw);
        self.rows_dirty = true;
    }

    /// Esc 语义（AC-02-2）：清空搜索词并恢复当前分组全量，返回是否确有内容被清空。
    pub fn clear_query(&mut self) -> bool {
        let cleared = self.view.clear_query();
        self.query_buffer.clear();
        self.rows_dirty = true;
        cleared
    }

    /// 切换分组：保留搜索词、筛选开关与排序（TC-SEARCH-004）。
    pub fn set_group(&mut self, group: AppGroup) {
        self.view.set_group(group);
        self.rows_dirty = true;
    }

    /// 设置筛选开关（全部 = 两个开关都关）。
    pub fn set_filters(&mut self, traced_only: bool, recent_only: bool) {
        self.view.set_traced_only(traced_only);
        self.view.set_recent_only(recent_only);
        self.rows_dirty = true;
    }

    /// 点击排序头：同列翻转、跨列升序（FR-02 规则 3），并写回配置。
    pub fn toggle_sort(&mut self, field: SortField) -> SortState {
        let state = self.view.toggle_sort(field);
        self.view.persist_into(&mut self.config);
        self.rows_dirty = true;
        state
    }

    /// 拖动列宽：夹取后写回配置（AC-02-3）。
    pub fn set_column_px(&mut self, column: uninstaller_core::search::ColumnKind, px: f32) {
        self.view.set_column_px(column, px);
        self.view.persist_into(&mut self.config);
    }

    /// 选择条目；`additive`（Ctrl）为追加/取消。
    pub fn select(&mut self, id: &str, additive: bool) {
        if additive {
            if let Some(pos) = self.selection.iter().position(|selected| selected == id) {
                self.selection.remove(pos);
                return;
            }
        } else {
            self.selection.clear();
        }
        self.selection.push(id.to_string());
    }

    /// 当前分组可见条目的 id 全选（Ctrl+A）。
    pub fn select_all_visible(&mut self) {
        self.selection = self
            .visible
            .iter()
            .filter_map(|index| self.apps.get(*index))
            .map(|app| app.id.clone())
            .collect();
    }

    /// 已选条目（按 `apps` 顺序返回引用）。
    #[must_use]
    pub fn selected_apps(&self) -> Vec<&InstalledApp> {
        self.apps
            .iter()
            .filter(|app| self.selection.iter().any(|selected| selected == &app.id))
            .collect()
    }

    /// 条目是否在选中集内。
    #[must_use]
    pub fn is_selected(&self, id: &str) -> bool {
        self.selection.iter().any(|selected| selected == id)
    }

    /// 单选条目（详情面板用）。
    #[must_use]
    pub fn single_selected(&self) -> Option<&InstalledApp> {
        if self.selection.len() != 1 {
            return None;
        }
        self.apps.iter().find(|app| app.id == self.selection[0])
    }
}

#[cfg(test)]
mod tests {
    use super::AppState;
    use crate::test_fixture::sample_apps;

    #[test]
    fn selection_supports_additive_toggle_and_reset() {
        let mut state = AppState::with_apps(sample_apps());
        state.select("a1", false);
        state.select("a2", true);
        assert_eq!(state.selection.len(), 2);
        state.select("a1", true);
        assert_eq!(state.selection, vec!["a2".to_string()]);
        state.select("a3", false);
        assert_eq!(state.selection, vec!["a3".to_string()]);
        assert!(state.single_selected().is_some());
    }

    #[test]
    fn query_changes_invalidate_rows_and_escape_clears() {
        let mut state = AppState::with_apps(sample_apps());
        state.set_query("code");
        assert!(state.rows_dirty);
        assert!(state.clear_query());
        assert!(state.query_buffer.is_empty());
        assert!(!state.clear_query(), "空搜索词再按 Esc 返回 false");
    }

    #[test]
    fn stale_or_empty_cache_is_not_primed() {
        let now = 1_800_000_000_i64;
        let mut fresh = sample_apps();
        for app in &mut fresh {
            app.scanned_at = now - 60;
        }
        let mut state = AppState::with_apps(Vec::new());
        assert_eq!(state.prime_from_cache_if_usable(fresh.clone(), now), 3);
        assert!(state.cache_hit);

        let mut stale = sample_apps();
        for app in &mut stale {
            app.scanned_at = now - 8 * 24 * 3_600;
        }
        let mut state = AppState::with_apps(Vec::new());
        assert_eq!(state.prime_from_cache_if_usable(stale, now), 0);
        assert!(!state.cache_hit, "过期缓存不置激励标记，交由全量扫描");
        assert_eq!(state.prime_from_cache_if_usable(Vec::new(), now), 0);
    }
}
