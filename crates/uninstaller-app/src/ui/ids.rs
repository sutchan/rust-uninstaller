// crates/uninstaller-app/src/ui/ids.rs v0.1.1
//! 语义化 kebab-case id 常量表（`docs/UI-UX-SPEC.md` §10）。
//!
//! 全表 33 个 id 在此集中登记，自动化测试与无障碍标识复用同一字符串。
//! `M1_IMPLEMENTED` 只列**本轮真实渲染**的 id，未落地的 id 仅在 `ALL` 中出现，
//! 以避免"常量存在即视为已实现"的误解。
//! 未使用常量是登记表的正常状态（后续任务逐条接线），故整模块放行 `dead_code`。
#![allow(dead_code)]

/// 主窗口根容器（布局骨架与快捷键作用域）。
pub const APP_SHELL: &str = "app-shell";
/// 顶部工具栏容器（位置可调）。
pub const TOOLBAR_CONTAINER: &str = "toolbar-container";
/// 搜索输入框（即时过滤，Esc 清空）。
pub const SEARCH_BOX: &str = "search-box";
/// 筛选栏（全部 / Traced / 最近安装）。
pub const FILTER_BAR: &str = "filter-bar";
/// 列表表头（排序与列宽）。
pub const SORT_HEADER: &str = "sort-header";
/// 应用列表（虚拟滚动、多选）。
pub const APP_LIST: &str = "app-list";
/// 列表次级工具栏（批量与导出入口）。
pub const APP_LIST_TOOLBAR: &str = "app-list-toolbar";
/// 右侧详情面板。
pub const APP_DETAIL_PANEL: &str = "app-detail-panel";
/// 详情面板「版本」字段（选中应用的版本，非产品版本）。
pub const APP_VERSION: &str = "app-version";
/// 详情面板「来源键」字段。
pub const APP_SOURCE_KEY: &str = "app-source-key";
/// 底部分组切换（四分组）。
pub const GROUP_SWITCHER: &str = "group-switcher";
/// 权限横幅（只读模式 / 权限不足）。
pub const PERMISSION_BANNER: &str = "permission-banner";
/// 提权引导流程。
pub const STARTUP_ELEVATION_FLOW: &str = "startup-elevation-flow";
/// 便携状态条。
pub const PORTABLE_STATUS_BAR: &str = "portable-status-bar";
/// 卸载向导对话框。
pub const UNINSTALL_WIZARD: &str = "uninstall-wizard";
/// 向导进度条。
pub const WIZARD_PROGRESS: &str = "wizard-progress";
/// 复核树。
pub const WIZARD_REVIEW_TREE: &str = "wizard-review-tree";
/// 风险徽标。
pub const RISK_BADGE: &str = "risk-badge";
/// 延迟删除面板。
pub const PENDING_DELETE_PANEL: &str = "pending-delete-panel";
/// 强制删除对话框。
pub const FORCE_REMOVAL_DIALOG: &str = "force-removal-dialog";
/// 批量操作栏。
pub const BATCH_ACTION_BAR: &str = "batch-action-bar";
/// 批量进度。
pub const BATCH_PROGRESS: &str = "batch-progress";
/// 启动项列表。
pub const STARTUP_LIST: &str = "startup-list";
/// 启动项详情。
pub const STARTUP_DETAIL_PANEL: &str = "startup-detail-panel";
/// 启动项操作栏。
pub const STARTUP_ACTION_BAR: &str = "startup-action-bar";
/// 安装追踪对话框。
pub const TRACE_INSTALL_DIALOG: &str = "trace-install-dialog";
/// 导出对话框。
pub const EXPORT_DIALOG: &str = "export-dialog";
/// 日志查看器。
pub const LOG_VIEWER: &str = "log-viewer";
/// 偏好设置对话框。
pub const PREFERENCES_DIALOG: &str = "preferences-dialog";
/// 语言选择器。
pub const LANGUAGE_SELECTOR: &str = "language-selector";
/// 主题选择器。
pub const THEME_SELECTOR: &str = "theme-selector";
/// 托盘菜单。
pub const TRAY_MENU: &str = "tray-menu";
/// 状态栏页脚版本（**不得**与 [`APP_VERSION`] 同 id）。
pub const APP_VERSION_FOOTER: &str = "app-version-footer";

/// §10 全量 id（顺序与文档表格一致）。
pub const ALL: &[&str] = &[
    APP_SHELL,
    TOOLBAR_CONTAINER,
    SEARCH_BOX,
    FILTER_BAR,
    SORT_HEADER,
    APP_LIST,
    APP_LIST_TOOLBAR,
    APP_DETAIL_PANEL,
    APP_VERSION,
    APP_SOURCE_KEY,
    GROUP_SWITCHER,
    PERMISSION_BANNER,
    STARTUP_ELEVATION_FLOW,
    PORTABLE_STATUS_BAR,
    UNINSTALL_WIZARD,
    WIZARD_PROGRESS,
    WIZARD_REVIEW_TREE,
    RISK_BADGE,
    PENDING_DELETE_PANEL,
    FORCE_REMOVAL_DIALOG,
    BATCH_ACTION_BAR,
    BATCH_PROGRESS,
    STARTUP_LIST,
    STARTUP_DETAIL_PANEL,
    STARTUP_ACTION_BAR,
    TRACE_INSTALL_DIALOG,
    EXPORT_DIALOG,
    LOG_VIEWER,
    PREFERENCES_DIALOG,
    LANGUAGE_SELECTOR,
    THEME_SELECTOR,
    TRAY_MENU,
    APP_VERSION_FOOTER,
];

/// M1（T12）已真实渲染的 id：主视图骨架 + 详情字段 + 权限横幅 + 页脚版本。
pub const M1_IMPLEMENTED: &[&str] = &[
    APP_SHELL,
    TOOLBAR_CONTAINER,
    SEARCH_BOX,
    FILTER_BAR,
    SORT_HEADER,
    APP_LIST,
    APP_LIST_TOOLBAR,
    APP_DETAIL_PANEL,
    APP_VERSION,
    APP_SOURCE_KEY,
    GROUP_SWITCHER,
    PERMISSION_BANNER,
    APP_VERSION_FOOTER,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_kebab_case() {
        for (i, id) in ALL.iter().enumerate() {
            assert!(
                id.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "id 必须是 kebab-case：{id}"
            );
            assert!(
                !id.starts_with('-') && !id.ends_with('-'),
                "首尾不得有连字符：{id}"
            );
            assert!(
                !ALL[..i].contains(id),
                "id 重复登记：{id}（同一字符串不得挂两个组件）"
            );
        }
        assert_eq!(ALL.len(), 33, "docs/UI-UX-SPEC.md §10 全表 33 个 id");
    }

    #[test]
    fn version_ids_are_distinct() {
        assert_ne!(
            APP_VERSION, APP_VERSION_FOOTER,
            "详情字段版本与页脚版本不得同 id（§10）"
        );
    }

    #[test]
    fn m1_subset_is_registered() {
        for id in M1_IMPLEMENTED {
            assert!(ALL.contains(id), "M1 子集必须是全表子集：{id}");
        }
        assert!(M1_IMPLEMENTED.contains(&APP_VERSION));
        assert!(M1_IMPLEMENTED.contains(&APP_VERSION_FOOTER));
    }
}
