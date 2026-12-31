// crates/uninstaller-core/src/types/config.rs v0.1.0
//! `AppConfig`：配置模型（docs/DATA-MODEL.md §2.9）。
//!
//! 配置文件不落任何绝对路径（ADR-004）；字段级默认值由各分节的 `Default`
//! 提供，容错解析见 [`crate::config`]。

use serde::{Deserialize, Serialize};

use super::config_sections::{
    AutoConfig, CleanupConfig, Exclusions, LoggingConfig, NetworkConfig, ScanConfig, TelemetryConfig, Timeouts,
    TracingConfig, UiConfig,
};
use super::config_view::{ColumnLayout, SortState, WindowState};

/// 界面语言（枚举校验，非法值回退 `ZhCn`，见 `docs/ARCHITECTURE.md` §15.6）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    /// 简体中文（基线语言，回退目标）。
    #[serde(rename = "zh-CN")]
    ZhCn,
    /// 繁体中文（台湾用语，人工审校）。
    #[serde(rename = "zh-Hant")]
    ZhHant,
    /// 英文（人工审校）。
    #[serde(rename = "en")]
    En,
}

/// 主题模式。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    /// 明亮。
    Light,
    /// 暗色。
    Dark,
    /// 跟随系统。
    System,
}

/// 工具栏位置。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolbarPosition {
    /// 顶部。
    Top,
    /// 底部。
    Bottom,
    /// 侧边。
    Side,
}

/// 应用配置（`config.json`）。字段顺序即 JSON 序列化顺序（`docs/DATA-MODEL.md` §2.9）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    /// 配置 schema 版本（当前 `1`；低于当前值触发迁移）。
    pub schema_version: u32,
    /// 界面语言。
    pub language: Language,
    /// 主题模式。
    pub theme: ThemeMode,
    /// 工具栏位置。
    pub toolbar_position: ToolbarPosition,
    /// 次级工具栏是否可见。
    pub show_secondary_toolbar: bool,
    /// 排序状态（排序字段/方向）。
    pub sorting: SortState,
    /// 列宽与可见性。
    pub columns: ColumnLayout,
    /// 窗口状态。
    pub window: WindowState,
    /// 超时配置。
    pub timeouts: Timeouts,
    /// 日志配置。
    pub logging: LoggingConfig,
    /// 清理配置。
    pub cleanup: CleanupConfig,
    /// 用户排除列表。
    pub exclusions: Exclusions,
    /// 扫描配置。
    pub scan: ScanConfig,
    /// 界面行为配置。
    pub ui: UiConfig,
    /// 网络开关（浏览器跳转）。
    pub network: NetworkConfig,
    /// 安装追踪配置。
    pub tracing: TracingConfig,
    /// 遥测开关（恒为 `false`）。
    pub telemetry: TelemetryConfig,
    /// 自动化与单实例配置。
    pub auto: AutoConfig,
}

impl Default for AppConfig {
    /// `AppConfig::default()`（docs/DATA-MODEL.md §2.9「默认值」段）。
    ///
    /// `language` 默认取 `ZhCn`（配置文件缺省/非法时的回退目标；首次启动的系统语言探测由
    /// app 层在写入配置前完成，见 `docs/DATA-MODEL.md` §2.9 注）。
    fn default() -> Self {
        Self {
            schema_version: 1,
            language: Language::ZhCn,
            theme: ThemeMode::System,
            toolbar_position: ToolbarPosition::Top,
            show_secondary_toolbar: true,
            sorting: SortState::default(),
            columns: ColumnLayout::default(),
            window: WindowState::default(),
            timeouts: Timeouts::default(),
            logging: LoggingConfig::default(),
            cleanup: CleanupConfig::default(),
            exclusions: Exclusions::default(),
            scan: ScanConfig::default(),
            ui: UiConfig::default(),
            network: NetworkConfig::default(),
            tracing: TracingConfig::default(),
            telemetry: TelemetryConfig::default(),
            auto: AutoConfig::default(),
        }
    }
}
