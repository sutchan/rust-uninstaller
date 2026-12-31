// crates/uninstaller-core/src/version.rs v0.1.0
//! 编译期版本信息。
//!
//! 版本号唯一来源是仓库根 `VERSION` 文件：`uninstaller-app` 的 `build.rs` 在构建期
//! 校验 `VERSION` 与 `CARGO_PKG_VERSION` 一致并注入 `APP_VERSION`/`APP_BUILD_ID`
//! （docs/ARCHITECTURE.md §15.4，D8/Q-08）。core 不设 `build.rs`，只暴露包版本，
//! 供纯逻辑层构造日志/导出头部的「产品版本」字段。

/// 产品版本号（来自根 `VERSION`，经 `[workspace.package].version` 传递）。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 应用名（用于日志与导出头部）。
pub const APP_NAME: &str = "rust-uninstaller";
