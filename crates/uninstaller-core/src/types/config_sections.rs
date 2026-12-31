// crates/uninstaller-core/src/types/config_sections.rs v0.1.0
//! 配置分节：超时、日志、清理、排除、扫描、界面、网络、追踪、遥测与自动化
//! （docs/DATA-MODEL.md §2.9，默认值见同节「默认值」段）。

use serde::{Deserialize, Serialize};

/// 超时配置（秒/毫秒）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timeouts {
    /// 卸载器默认超时（秒，默认 600；QA 固定测试配置可用 60s）。
    pub uninstaller_secs: u32,
    /// 安装追踪默认时长（秒，默认 1800）。
    pub trace_secs: u32,
    /// 单次大小估算预算（毫秒，默认 2000）。
    pub size_estimate_ms: u32,
}
impl Default for Timeouts {
    fn default() -> Self {
        Self {
            uninstaller_secs: 600,
            trace_secs: 1800,
            size_estimate_ms: 2000,
        }
    }
}

/// 日志级别（数值越大越详细）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    /// 仅错误。
    Error,
    /// 警告与错误。
    Warn,
    /// 默认级别。
    Info,
    /// 调试（含缺失 i18n 键回退记录）。
    Debug,
}

/// 日志配置。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// 日志级别（默认 `Info`）。
    pub level: LogLevel,
    /// 保留最近 N 个会话日志文件（默认 10）。
    pub retention_sessions: u32,
}
impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: LogLevel::Info,
            retention_sessions: 10,
        }
    }
}

/// 清理相关配置。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupConfig {
    /// 删除前移入隔离区（默认关闭）。
    pub quarantine_files: bool,
    /// 删除注册表键前导出 `.reg` 备份（默认开启）。
    pub backup_registry: bool,
    /// `critical && !locked` 需输入应用名确认（默认开启）。
    pub confirm_critical_typing: bool,
}
impl Default for CleanupConfig {
    fn default() -> Self {
        Self {
            quarantine_files: false,
            backup_registry: true,
            confirm_critical_typing: true,
        }
    }
}

/// 用户排除列表（命中即 `locked`；不落系统路径）。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exclusions {
    /// 用户级路径排除（允许绝对路径，属用户数据）。
    pub paths: Vec<String>,
    /// 发布者排除。
    pub publishers: Vec<String>,
    /// 注册表键模式排除。
    pub key_patterns: Vec<String>,
}

/// 扫描配置。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScanConfig {
    /// 「最近安装」判定天数（默认 30）。
    pub recent_install_days: u32,
    /// 是否扫描 Store 应用（默认开启；Win7 能力缺失时忽略）。
    pub include_store: bool,
    /// 目录遍历深度上限（默认 8）。
    pub size_depth_limit: u32,
    /// 目录遍历条目上限（默认 50000）。
    pub size_entry_limit: u32,
}
impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            recent_install_days: 30,
            include_store: true,
            size_depth_limit: 8,
            size_entry_limit: 50_000,
        }
    }
}

/// 界面行为配置。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiConfig {
    /// 行高（逻辑像素，默认 40）。
    pub row_height: f32,
    /// 显示「估算」标记（默认开启）。
    pub show_estimated_marker: bool,
    /// 退出前确认（默认关闭）。
    pub confirm_on_exit: bool,
}
impl Default for UiConfig {
    fn default() -> Self {
        Self {
            row_height: 40.0,
            show_estimated_marker: true,
            confirm_on_exit: false,
        }
    }
}

/// 网络相关配置（除用户显式触发的浏览器跳转外不发网络请求）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkConfig {
    /// 允许 Ctrl+W/Ctrl+G 打开浏览器（默认开启）。
    pub browser_jumps_enabled: bool,
}
impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            browser_jumps_enabled: true,
        }
    }
}

/// 安装追踪配置。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TracingConfig {
    /// 是否启用安装追踪入口（默认开启）。
    pub enabled: bool,
    /// 是否优先使用驱动增强（P3，默认关闭）。
    pub prefer_driver_enhancement: bool,
    /// 保留追踪会话数（默认 20）。
    pub keep_sessions: u32,
}
impl Default for TracingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            prefer_driver_enhancement: false,
            keep_sessions: 20,
        }
    }
}

/// 遥测配置（NFR-08：恒为关闭，仅作显式声明）。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetryConfig {
    /// 恒为 `false`；反序列化到 `true` 时由配置校验强制回正并记 Warn。
    pub enabled: bool,
}

/// 自动化与单实例配置。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoConfig {
    /// 单实例（默认开启）。
    pub single_instance: bool,
}
impl Default for AutoConfig {
    fn default() -> Self {
        Self {
            single_instance: true,
        }
    }
}
