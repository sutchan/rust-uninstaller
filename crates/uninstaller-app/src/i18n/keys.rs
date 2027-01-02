// crates/uninstaller-app/src/i18n/keys.rs v0.1.0
//! 界面词条键常量（T14）：键只在 [`super::catalog_zh_cn`] 里定义一次，代码里一律引用这里，
//! 避免手写字符串拼错（单测断言每个常量都能查到词条）。

pub const BTN_SAVE_LOG: &str = "btn.save_log";

pub const DIALOG_GL_LOG_HINT: &str = "dialog.gl_unsupported.log_hint";
pub const DIALOG_GL_REASON: &str = "dialog.gl_unsupported.reason";
pub const DIALOG_GL_SUGGEST_CLI: &str = "dialog.gl_unsupported.suggestion_cli";
pub const DIALOG_GL_SUGGEST_DRIVER: &str = "dialog.gl_unsupported.suggestion_driver";
pub const DIALOG_GL_SUGGEST_SESSION: &str = "dialog.gl_unsupported.suggestion_session";
pub const DIALOG_GL_TITLE: &str = "dialog.gl_unsupported.title";
pub const BANNER_READ_ONLY: &str = "banner.read_only";

pub const BTN_BATCH_FORCE_DELETE: &str = "btn.batch_force_delete";
pub const BTN_BATCH_UNINSTALL: &str = "btn.batch_uninstall";

pub const BTN_CLEAR_SEARCH_SHORT: &str = "btn.clear_search_short";
pub const BTN_COPY: &str = "btn.copy";
pub const BTN_ELEVATE: &str = "btn.elevate";
pub const BTN_EXPORT: &str = "btn.export";
pub const BTN_FORCE_DELETE: &str = "btn.force_delete";
pub const BTN_JUMP_FOLDER: &str = "btn.jump_folder";
pub const BTN_JUMP_GOOGLE: &str = "btn.jump_google";
pub const BTN_JUMP_REGISTRY: &str = "btn.jump_registry";
pub const BTN_JUMP_WEBSITE: &str = "btn.jump_website";
pub const BTN_REFRESH: &str = "btn.refresh";
pub const BTN_REMOVE_ENTRY: &str = "btn.remove_entry";
pub const BTN_UNINSTALL: &str = "btn.uninstall";

pub const LABEL_GL_VERSION_UNKNOWN: &str = "label.gl_version_unknown";
pub const LABEL_FILTER_ALL: &str = "label.filter.all";
pub const LABEL_FILTER_RECENT: &str = "label.filter.recent";
pub const LABEL_FILTER_TRACED: &str = "label.filter.traced";
pub const LABEL_FILTER_TRACED_RECENT: &str = "label.filter.traced_recent";

pub const LABEL_GROUP_APPS: &str = "label.group.apps";
pub const LABEL_GROUP_HIDDEN: &str = "label.group.hidden";
pub const LABEL_GROUP_STORE: &str = "label.group.store";
pub const LABEL_GROUP_SYSTEM: &str = "label.group.system";

pub const HINT_BATCH_PENDING: &str = "hint.batch_pending";
pub const HINT_CLEAR_SEARCH: &str = "hint.clear_search";
pub const HINT_FORCE_DELETE_PENDING: &str = "hint.force_delete_pending";
pub const HINT_INVALID_HOMEPAGE: &str = "hint.invalid_homepage";
pub const HINT_MISSING_HOMEPAGE: &str = "hint.missing_homepage";
pub const HINT_MISSING_INSTALL_LOCATION: &str = "hint.missing_install_location";
pub const HINT_MISSING_NAME: &str = "hint.missing_name";
pub const HINT_MISSING_REGISTRY_KEY: &str = "hint.missing_registry_key";
pub const HINT_READ_ONLY_REGISTRY: &str = "hint.read_only_registry";
pub const HINT_REFRESH: &str = "hint.refresh";
pub const HINT_SEARCH_BOX: &str = "hint.search_box";
pub const HINT_UNINSTALL_PENDING: &str = "hint.uninstall_pending";

pub const LABEL_ABOUT_BODY: &str = "label.about_body";
pub const LABEL_ABOUT_BUILD: &str = "label.about_build";
pub const LABEL_ABOUT_TITLE: &str = "label.about_title";
pub const LABEL_ABOUT_VERSION: &str = "label.about_version";
pub const LABEL_COLUMN_INSTALLED: &str = "label.column_installed";
pub const LABEL_COLUMN_NAME: &str = "label.column_name";
pub const LABEL_COLUMN_SIZE: &str = "label.column_size";
pub const LABEL_COLUMN_TRACED: &str = "label.column_traced";
pub const LABEL_DETAIL_EMPTY: &str = "label.detail_empty";
pub const LABEL_DETAIL_EMPTY_HINT: &str = "label.detail_empty_hint";
pub const LABEL_EMPTY_GROUP: &str = "label.empty_group";
pub const LABEL_EMPTY_NO_MATCH: &str = "label.empty_no_match";
pub const LABEL_ESTIMATED: &str = "label.estimated";
pub const LABEL_FIELD_GROUP: &str = "label.field_group";
pub const LABEL_FIELD_INSTALL_DATE: &str = "label.field_install_date";
pub const LABEL_FIELD_INSTALL_PATH: &str = "label.field_install_path";
pub const LABEL_FIELD_PUBLISHER: &str = "label.field_publisher";
pub const LABEL_FIELD_SIZE: &str = "label.field_size";
pub const LABEL_FIELD_SOURCE_KEY: &str = "label.field_source_key";
pub const LABEL_FIELD_UNINSTALL_COMMAND: &str = "label.field_uninstall_command";
pub const LABEL_FIELD_UPDATE_DATE: &str = "label.field_update_date";
pub const LABEL_FIELD_VERSION: &str = "label.field_version";
pub const LABEL_FILTER: &str = "label.filter";
pub const LABEL_NO: &str = "label.no";
pub const LABEL_SEARCH_MS: &str = "label.search_ms";
pub const LABEL_SELECTED_COUNT: &str = "label.selected_count";
pub const LABEL_SORT: &str = "label.sort";
pub const LABEL_SORT_ASCENDING: &str = "label.sort_ascending";
pub const LABEL_SORT_DESCENDING: &str = "label.sort_descending";
pub const LABEL_SORT_NAME: &str = "label.sort_name";
pub const LABEL_STAGE: &str = "label.stage";
pub const LABEL_SUMMARY_GROUP: &str = "label.summary_group";
pub const LABEL_SUMMARY_SIZE: &str = "label.summary_size";
pub const LABEL_SUMMARY_TITLE: &str = "label.summary_title";
pub const LABEL_TOTAL: &str = "label.total";
pub const LABEL_TRACE_FLAGS: &str = "label.trace_flags";

pub const LABEL_YES: &str = "label.yes";

pub const MENU_ABOUT: &str = "menu.about";
pub const MENU_ACTION: &str = "menu.action";
pub const MENU_CLEAR_SEARCH: &str = "menu.clear_search";
pub const MENU_EXIT: &str = "menu.exit";
pub const MENU_FILE: &str = "menu.file";
pub const MENU_FORCE_DELETE: &str = "menu.force_delete";
pub const MENU_HELP: &str = "menu.help";
pub const MENU_JUMP_FOLDER: &str = "menu.jump_folder";
pub const MENU_JUMP_GOOGLE: &str = "menu.jump_google";
pub const MENU_JUMP_REGISTRY: &str = "menu.jump_registry";
pub const MENU_JUMP_WEBSITE: &str = "menu.jump_website";
pub const MENU_LOG_VIEWER: &str = "menu.log_viewer";
pub const MENU_PREFERENCES: &str = "menu.preferences";
pub const MENU_REFRESH: &str = "menu.refresh";
pub const MENU_REMOVE_ENTRY: &str = "menu.remove_entry";
pub const MENU_STARTUP_VIEW: &str = "menu.startup_view";
pub const MENU_TOOLS: &str = "menu.tools";
pub const MENU_TRACE_INSTALL: &str = "menu.trace_install";
pub const MENU_UNINSTALL: &str = "menu.uninstall";
pub const MENU_VIEW: &str = "menu.view";

pub const STATUS_CACHE_LOADED: &str = "status.cache_loaded";
pub const STATUS_CACHE_VERSION_NEWER: &str = "status.cache_version_newer";
pub const STATUS_CONFIG_LANGUAGE_INVALID: &str = "status.config_language_invalid";
pub const STATUS_CONFIG_PARSE_FAILED: &str = "status.config_parse_failed";
pub const STATUS_CONFIG_READ_FAILED: &str = "status.config_read_failed";
pub const STATUS_CONFIG_WRITE_FAILED: &str = "status.config_write_failed";
pub const STATUS_DB_BUSY: &str = "status.db_busy";
pub const STATUS_DB_MIGRATION_FAILED: &str = "status.db_migration_failed";
pub const STATUS_COPIED_SOURCE_KEY: &str = "status.copied_source_key";
pub const STATUS_ELEVATE_FAILED: &str = "status.elevate_failed";
pub const STATUS_ELEVATE_REQUESTED: &str = "status.elevate_requested";
pub const STATUS_EXE_MISSING: &str = "status.exe_missing";
pub const STATUS_FOLDER_FAILED: &str = "status.folder_failed";
pub const STATUS_FOLDER_OPENED: &str = "status.folder_opened";
pub const STATUS_LOG_SAVE_FAILED: &str = "status.log_save_failed";
pub const STATUS_LOG_SAVED: &str = "status.log_saved";
pub const STATUS_NEED_SELECTION: &str = "status.need_selection";
pub const STATUS_REGISTRY_BLOCKED: &str = "status.registry_blocked";
pub const STATUS_REGISTRY_FAILED: &str = "status.registry_failed";
pub const STATUS_REGISTRY_OPENED: &str = "status.registry_opened";
pub const STATUS_SCAN_DONE: &str = "status.scan_done";
pub const STATUS_SCAN_FAILED: &str = "status.scan_failed";
pub const STATUS_SCAN_INCOMPLETE: &str = "status.scan_incomplete";
pub const STATUS_SEARCH_CLEARED: &str = "status.search_cleared";
pub const STATUS_SEARCH_FAILED: &str = "status.search_failed";
pub const STATUS_SEARCHED: &str = "status.searched";
pub const STATUS_URL_FAILED: &str = "status.url_failed";
pub const STATUS_URL_OPENED: &str = "status.url_opened";

/// 全部键常量（供引用完整性与格式单测遍历）。
#[cfg(test)]
pub const ALL: &[&str] = &[
    BANNER_READ_ONLY,
    BTN_SAVE_LOG,
    BTN_BATCH_FORCE_DELETE,
    BTN_BATCH_UNINSTALL,
    BTN_CLEAR_SEARCH_SHORT,
    BTN_COPY,
    BTN_ELEVATE,
    BTN_EXPORT,
    BTN_FORCE_DELETE,
    BTN_JUMP_FOLDER,
    BTN_JUMP_GOOGLE,
    BTN_JUMP_REGISTRY,
    BTN_JUMP_WEBSITE,
    BTN_REFRESH,
    BTN_REMOVE_ENTRY,
    BTN_UNINSTALL,
    LABEL_GL_VERSION_UNKNOWN,
    LABEL_FILTER_ALL,
    LABEL_FILTER_RECENT,
    LABEL_FILTER_TRACED,
    LABEL_FILTER_TRACED_RECENT,
    LABEL_GROUP_APPS,
    LABEL_GROUP_HIDDEN,
    LABEL_GROUP_STORE,
    LABEL_GROUP_SYSTEM,
    DIALOG_GL_LOG_HINT,
    DIALOG_GL_REASON,
    DIALOG_GL_SUGGEST_CLI,
    DIALOG_GL_SUGGEST_DRIVER,
    DIALOG_GL_SUGGEST_SESSION,
    DIALOG_GL_TITLE,
    HINT_BATCH_PENDING,
    HINT_CLEAR_SEARCH,
    HINT_FORCE_DELETE_PENDING,
    HINT_INVALID_HOMEPAGE,
    HINT_MISSING_HOMEPAGE,
    HINT_MISSING_INSTALL_LOCATION,
    HINT_MISSING_NAME,
    HINT_MISSING_REGISTRY_KEY,
    HINT_READ_ONLY_REGISTRY,
    HINT_REFRESH,
    HINT_SEARCH_BOX,
    HINT_UNINSTALL_PENDING,
    LABEL_ABOUT_BODY,
    LABEL_ABOUT_BUILD,
    LABEL_ABOUT_TITLE,
    LABEL_ABOUT_VERSION,
    LABEL_COLUMN_INSTALLED,
    LABEL_COLUMN_NAME,
    LABEL_COLUMN_SIZE,
    LABEL_COLUMN_TRACED,
    LABEL_DETAIL_EMPTY,
    LABEL_DETAIL_EMPTY_HINT,
    LABEL_EMPTY_GROUP,
    LABEL_EMPTY_NO_MATCH,
    LABEL_ESTIMATED,
    LABEL_FIELD_GROUP,
    LABEL_FIELD_INSTALL_DATE,
    LABEL_FIELD_INSTALL_PATH,
    LABEL_FIELD_PUBLISHER,
    LABEL_FIELD_SIZE,
    LABEL_FIELD_SOURCE_KEY,
    LABEL_FIELD_UNINSTALL_COMMAND,
    LABEL_FIELD_UPDATE_DATE,
    LABEL_FIELD_VERSION,
    LABEL_FILTER,
    LABEL_NO,
    LABEL_SEARCH_MS,
    LABEL_SELECTED_COUNT,
    LABEL_SORT,
    LABEL_SORT_ASCENDING,
    LABEL_SORT_DESCENDING,
    LABEL_SORT_NAME,
    LABEL_STAGE,
    LABEL_SUMMARY_GROUP,
    LABEL_SUMMARY_SIZE,
    LABEL_SUMMARY_TITLE,
    LABEL_TOTAL,
    LABEL_TRACE_FLAGS,
    LABEL_YES,
    MENU_ABOUT,
    MENU_ACTION,
    MENU_CLEAR_SEARCH,
    MENU_EXIT,
    MENU_FILE,
    MENU_FORCE_DELETE,
    MENU_HELP,
    MENU_JUMP_FOLDER,
    MENU_JUMP_GOOGLE,
    MENU_JUMP_REGISTRY,
    MENU_JUMP_WEBSITE,
    MENU_LOG_VIEWER,
    MENU_PREFERENCES,
    MENU_REFRESH,
    MENU_REMOVE_ENTRY,
    MENU_STARTUP_VIEW,
    MENU_TOOLS,
    MENU_TRACE_INSTALL,
    MENU_UNINSTALL,
    MENU_VIEW,
    STATUS_CACHE_LOADED,
    STATUS_CACHE_VERSION_NEWER,
    STATUS_CONFIG_LANGUAGE_INVALID,
    STATUS_CONFIG_PARSE_FAILED,
    STATUS_CONFIG_READ_FAILED,
    STATUS_CONFIG_WRITE_FAILED,
    STATUS_DB_BUSY,
    STATUS_DB_MIGRATION_FAILED,
    STATUS_COPIED_SOURCE_KEY,
    STATUS_ELEVATE_FAILED,
    STATUS_ELEVATE_REQUESTED,
    STATUS_EXE_MISSING,
    STATUS_FOLDER_FAILED,
    STATUS_FOLDER_OPENED,
    STATUS_LOG_SAVE_FAILED,
    STATUS_LOG_SAVED,
    STATUS_NEED_SELECTION,
    STATUS_REGISTRY_BLOCKED,
    STATUS_REGISTRY_FAILED,
    STATUS_REGISTRY_OPENED,
    STATUS_SCAN_DONE,
    STATUS_SCAN_FAILED,
    STATUS_SCAN_INCOMPLETE,
    STATUS_SEARCH_CLEARED,
    STATUS_SEARCH_FAILED,
    STATUS_SEARCHED,
    STATUS_URL_FAILED,
    STATUS_URL_OPENED,
];
