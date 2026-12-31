// crates/uninstaller-core/src/types/mod.rs v0.1.0
//! 领域类型（字段级定义见 docs/DATA-MODEL.md §2）。
//!
//! 本轮（T08）落地：分组/来源、`InstalledApp`、`CleanupItem`、`AppConfig`、
//! 追踪会话与记录、延迟删除条目与错误种类；`StartupEntry`、`UninstallSession`、
//! `BatchJob`、`ExportPayload` 随 T09~T11 与导出/启动项服务一并落地（见 `docs/STATE.md`）。

pub mod app;
pub mod cleanup;
pub mod config;
pub mod config_sections;
pub mod config_view;
pub mod error_kind;
pub mod group;
pub mod pending;
pub mod service;
pub mod trace;
pub mod trace_enums;

pub use app::{AppArch, InstalledApp, SizeUnavailable};
pub use cleanup::{CleanupItem, CleanupKind, CleanupOrigin, OpResult, RiskLevel};
pub use config::{AppConfig, Language, ThemeMode, ToolbarPosition};
pub use config_sections::{
    AutoConfig, CleanupConfig, Exclusions, LogLevel, LoggingConfig, NetworkConfig, ScanConfig,
    TelemetryConfig, Timeouts, TracingConfig, UiConfig,
};
pub use config_view::{ColumnLayout, SortDirection, SortField, SortState, WindowState};
pub use error_kind::ErrorKind;
pub use group::{AppGroup, AppSource, AppSourceKind};
pub use pending::{PendingDeleteEntry, PendingKind, PendingState};
pub use service::ServiceSnapshot;
pub use trace::{TraceRecord, TraceSession};
pub use trace_enums::{
    DegradeReason, TraceOp, TraceProviderKind, TraceRole, TraceSessionStatus, TraceTarget,
};
