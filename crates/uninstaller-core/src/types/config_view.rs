// crates/uninstaller-core/src/types/config_view.rs v0.1.0
//! 配置中的排序、列宽与窗口状态（docs/DATA-MODEL.md §2.9）。

use serde::{Deserialize, Serialize};

/// 排序字段。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortField {
    /// 按名称。
    Name,
    /// 按大小。
    Size,
    /// 按安装日期。
    InstallDate,
    /// 按更新日期。
    UpdateDate,
}

/// 排序方向。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    /// 升序。
    Ascending,
    /// 降序。
    Descending,
}

/// 排序状态（重启后保持，AC-02-3）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortState {
    /// 排序字段。
    pub field: SortField,
    /// 排序方向。
    pub direction: SortDirection,
}

impl Default for SortState {
    fn default() -> Self {
        Self {
            field: SortField::Name,
            direction: SortDirection::Ascending,
        }
    }
}

/// 列表列宽（像素）。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColumnLayout {
    /// 名称列宽度。
    pub name_px: f32,
    /// 大小列宽度。
    pub size_px: f32,
    /// 安装日期列宽度。
    pub installed_px: f32,
    /// Traced 列宽度。
    pub traced_px: f32,
}

impl Default for ColumnLayout {
    fn default() -> Self {
        Self {
            name_px: 320.0,
            size_px: 110.0,
            installed_px: 130.0,
            traced_px: 72.0,
        }
    }
}

/// 主窗口状态。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowState {
    /// 窗口宽度（逻辑像素）。
    pub width: f32,
    /// 窗口高度（逻辑像素）。
    pub height: f32,
    /// 是否最大化。
    pub maximized: bool,
    /// 详情面板宽度。
    pub detail_panel_px: f32,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            width: 1100.0,
            height: 720.0,
            maximized: false,
            detail_panel_px: 360.0,
        }
    }
}
