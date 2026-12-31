// crates/uninstaller-core/src/types/service.rs v0.1.0
//! 服务/驱动状态快照（docs/DATA-MODEL.md §2.5 `ServiceSnapshot`）。

use serde::{Deserialize, Serialize};

/// 清理前的服务/驱动状态快照（用于复核展示与失败回滚参考）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceSnapshot {
    /// 服务名（`QueryServiceConfigW` 的 `lpServiceName`）。
    pub service_name: String,
    /// 显示名。
    pub display_name: Option<String>,
    /// 启动类型：`boot` / `system` / `auto` / `manual` / `disabled` / `unknown`。
    pub start_type: String,
    /// 当前状态：`running` / `stopped` / `stop_pending` / `unknown`。
    pub state: String,
    /// 映像路径（`ImagePath`）。
    pub image_path: Option<String>,
    /// 是否驱动（`SERVICE_DRIVER`）。
    pub is_driver: bool,
    /// 依赖该服务的服务名（`EnumDependentServicesW`）。
    pub dependents: Vec<String>,
}
