// crates/uninstaller-core/src/search/sort.rs v0.1.0
//! 列表排序（FR-02 规则 3、AC-02-3）。
//!
//! 排序键口径（本模块固化，UI 与导出共用）：
//! 1. 主键由 `SortState` 的字段与方向决定；
//! 2. **未知值（`None`）恒排末尾**，升序与降序都一样（降序不会把「未知」顶到最前）；
//! 3. 主键相同时按归一化名称升序、再按 `id` 升序兜底，保证同一数据每次排序结果一致。

use std::cmp::Ordering;

use crate::types::app::InstalledApp;
use crate::types::config_view::{SortDirection, SortField, SortState};

/// 按方向翻转有序比较结果。
fn with_direction(ordering: Ordering, direction: SortDirection) -> Ordering {
    match direction {
        SortDirection::Ascending => ordering,
        SortDirection::Descending => ordering.reverse(),
    }
}

/// 可选键比较：`None` 视为最大（恒排末尾），仅有值时受方向影响。
fn cmp_optional<T: Ord>(a: Option<&T>, b: Option<&T>, direction: SortDirection) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(left), Some(right)) => with_direction(left.cmp(right), direction),
    }
}

/// 比较两条条目的排序键（`SortField` × `SortDirection`，含确定性兜底）。
#[must_use]
pub fn compare_apps(a: &InstalledApp, b: &InstalledApp, state: SortState) -> Ordering {
    let primary = match state.field {
        SortField::Name => with_direction(
            a.display_name_norm.cmp(&b.display_name_norm),
            state.direction,
        ),
        SortField::Size => cmp_optional(
            a.size_bytes.as_ref(),
            b.size_bytes.as_ref(),
            state.direction,
        ),
        SortField::InstallDate => cmp_optional(
            a.install_date.as_ref(),
            b.install_date.as_ref(),
            state.direction,
        ),
        SortField::UpdateDate => cmp_optional(
            a.update_date.as_ref(),
            b.update_date.as_ref(),
            state.direction,
        ),
    };
    primary
        .then_with(|| a.display_name_norm.cmp(&b.display_name_norm))
        .then_with(|| a.id.cmp(&b.id))
}

/// 就地排序条目切片（`Vec<InstalledApp>` 的全量列表与缓存回填用）。
pub fn sort_apps(apps: &mut [InstalledApp], state: SortState) {
    apps.sort_by(|a, b| compare_apps(a, b, state));
}

/// 返回排序后的索引序列（视图模型借用原切片，不克隆条目）。
#[must_use]
pub fn sorted_indices(apps: &[InstalledApp], state: SortState) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..apps.len()).collect();
    indices.sort_by(|left, right| {
        let (a, b) = (&apps[*left], &apps[*right]);
        compare_apps(a, b, state)
    });
    indices
}
