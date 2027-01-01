// crates/uninstaller-core/src/search/view.rs v0.1.0
//! 列表视图模型：搜索词、筛选、排序与列宽记忆（T11；FR-02、AC-02-1~AC-02-4）。
//!
//! 职责边界：本模块只维护**列表视图状态**（搜索词/筛选/排序/列宽）并输出可见行序列；
//! 按键绑定（Esc）、控件绘制与「≤100ms 呈现」的 UI 侧计时属 T12 的 egui 层，
//! 但落库口径（`AppConfig.sorting` / `AppConfig.columns`）在这里固化，重启后按 `from_config` 复原。

use crate::types::config::AppConfig;
use crate::types::config_view::{ColumnLayout, SortDirection, SortField, SortState};
use crate::types::group::AppGroup;

use super::filter::Filter;
use super::query::Query;

/// 可调列（与 `ColumnLayout` 字段一一对应）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnKind {
    /// 名称列。
    Name,
    /// 大小列。
    Size,
    /// 安装日期列。
    Installed,
    /// Traced 列。
    Traced,
}

/// 列宽下限（逻辑像素），防止拖拽后列不可见。
pub const MIN_COLUMN_PX: f32 = 48.0;

/// 空列表原因（供界面选择空状态文案与「清空搜索」按钮）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyState {
    /// 有可见条目。
    Entries,
    /// 当前筛选/搜索词下无匹配（`docs/PRD.md` FR-02 异常分支）。
    NoMatch,
}

/// 列表视图状态（搜索 + 筛选 + 排序 + 列宽）。
#[derive(Clone, Debug, PartialEq)]
pub struct ListView {
    query: Query,
    filter: Filter,
    sort: SortState,
    columns: ColumnLayout,
}

impl ListView {
    /// 以默认排序/列宽创建，分组固定为 `group`。
    #[must_use]
    pub fn new(group: AppGroup) -> Self {
        Self {
            query: Query::default(),
            filter: Filter {
                group: Some(group),
                ..Filter::default()
            },
            sort: SortState::default(),
            columns: ColumnLayout::default(),
        }
    }

    /// 从已解析配置复原视图状态（AC-02-3：重启后排序与列宽保持）。
    #[must_use]
    pub fn from_config(config: &AppConfig, group: AppGroup) -> Self {
        Self {
            sort: config.sorting,
            columns: config.columns.clone(),
            ..Self::new(group)
        }
    }

    /// 当前搜索词。
    #[must_use]
    pub fn query(&self) -> &Query {
        &self.query
    }

    /// 当前筛选条件。
    #[must_use]
    pub fn filter(&self) -> &Filter {
        &self.filter
    }

    /// 当前分组（`filter.group` 必有值）。
    #[must_use]
    pub fn group(&self) -> AppGroup {
        self.filter.group.unwrap_or(AppGroup::Apps)
    }

    /// 当前排序状态。
    #[must_use]
    pub fn sort(&self) -> SortState {
        self.sort
    }

    /// 当前列宽。
    #[must_use]
    pub fn columns(&self) -> &ColumnLayout {
        &self.columns
    }

    /// 输入变更（AC-02-1 的数据入口；空串即恢复全量）。
    pub fn set_query(&mut self, raw: &str) {
        self.query = Query::new(raw);
    }

    /// Esc 语义（AC-02-2）：一次清空搜索词，返回是否确有内容被清空。
    pub fn clear_query(&mut self) -> bool {
        let had_query = !self.query.is_empty();
        self.query = Query::default();
        had_query
    }

    /// 切换分组：**保留搜索词、筛选开关与排序**（TC-SEARCH-004）。
    pub fn set_group(&mut self, group: AppGroup) {
        self.filter.group = Some(group);
    }

    /// 设置「仅追踪」筛选。
    pub fn set_traced_only(&mut self, on: bool) {
        self.filter.traced_only = on;
    }

    /// 设置「仅最近安装」筛选。
    pub fn set_recent_only(&mut self, on: bool) {
        self.filter.recent_only = on;
    }

    /// 点击排序头：同列翻转方向，跨列切到新列并取升序（FR-02 规则 3）。
    pub fn toggle_sort(&mut self, field: SortField) -> SortState {
        self.sort = if self.sort.field == field {
            let direction = match self.sort.direction {
                SortDirection::Ascending => SortDirection::Descending,
                SortDirection::Descending => SortDirection::Ascending,
            };
            SortState { field, direction }
        } else {
            SortState {
                field,
                direction: SortDirection::Ascending,
            }
        };
        self.sort
    }

    /// 显式设置排序（配置文件的非法组合已由 `crate::config` 回退）。
    pub fn set_sort(&mut self, state: SortState) {
        self.sort = state;
    }

    /// 拖动列宽：低于 [`MIN_COLUMN_PX`] 或非有限值一律夹到下限，返回实际生效值。
    pub fn set_column_px(&mut self, column: ColumnKind, px: f32) -> f32 {
        let applied = if px.is_finite() {
            px.max(MIN_COLUMN_PX)
        } else {
            MIN_COLUMN_PX
        };
        match column {
            ColumnKind::Name => self.columns.name_px = applied,
            ColumnKind::Size => self.columns.size_px = applied,
            ColumnKind::Installed => self.columns.installed_px = applied,
            ColumnKind::Traced => self.columns.traced_px = applied,
        }
        applied
    }

    /// 把排序与列宽写回配置（AC-02-3；落盘由 app 层 `ConfigService` 负责）。
    pub fn persist_into(&self, config: &mut AppConfig) {
        config.sorting = self.sort;
        config.columns = self.columns.clone();
    }
}
