// crates/uninstaller-core/src/types/group.rs v0.1.0
//! 分组与来源类型（docs/DATA-MODEL.md §2.1）。

use serde::{Deserialize, Serialize};

/// 四类分组（PRD FR-01 规则 1）。Win7 无 Store 分组。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppGroup {
    /// 桌面应用：注册表卸载键、Windows Installer 等常规来源。
    Apps,
    /// 系统更新与组件：多为 Microsoft 发布。
    System,
    /// 隐藏项：`SystemComponent=1` 或设计为不供常规卸载。
    Hidden,
    /// Microsoft Store Apps（Appx/MSIX，Win8+）。
    Store,
}

/// 单个应用条目的来源类型（一个条目可聚合多个来源）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppSourceKind {
    /// HKLM/HKCU 64 位视图 Uninstall 键。
    RegistryUninstall64,
    /// `Wow6432Node` Uninstall 键（32 位视图）。
    RegistryUninstall32,
    /// `MsiEnumProductsW` 枚举的 Windows Installer 产品。
    MsiProduct,
    /// `Classes\Installer\UserData\*\Products\*\InstallProperties`。
    MsiInstallProperties,
    /// PackageManager / Appx 注册表。
    AppxPackage,
    /// 用户手动添加或自定义条目。
    Manual,
}

/// 一条来源记录（去重后聚合进 `InstalledApp.sources` / `source_keys`）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSource {
    /// 来源类型。
    pub kind: AppSourceKind,
    /// 来源唯一键：注册表键路径、MSI ProductCode、Appx PackageFullName。
    pub source_key: String,
    /// 该来源是否被权限/编码问题降级读取。
    pub limited_access: bool,
}

impl AppSource {
    /// 构造来源记录。
    pub fn new(kind: AppSourceKind, source_key: impl Into<String>, limited_access: bool) -> Self {
        Self {
            kind,
            source_key: source_key.into(),
            limited_access,
        }
    }
}
