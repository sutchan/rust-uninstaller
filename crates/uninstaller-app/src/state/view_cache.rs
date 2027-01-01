// crates/uninstaller-app/src/state/view_cache.rs v0.1.0
//! 可见行缓存与派生统计（T12）。
//!
//! 搜索/排序只在**输入或数据变化时**重算一次（`rows_dirty`），每帧绘制只读缓存，
//! 这样 10k 条目下滚动与重绘都不再付出排序成本（AC-02-1 的后半段）。

use std::time::Instant;

use uninstaller_core::search::EmptyState;
use uninstaller_core::types::app::InstalledApp;
use uninstaller_core::types::group::AppGroup;

use super::app_state::AppState;

/// 底部分组切换的四个分组（Win7 无 Store 由能力探测决定，T15 处理）。
pub const GROUP_ORDER: [AppGroup; 4] = [
    AppGroup::Apps,
    AppGroup::System,
    AppGroup::Hidden,
    AppGroup::Store,
];

impl AppState {
    /// 需要时重算可见行，并记录「搜索词 → 呈现行」耗时（毫秒）。
    pub fn ensure_rows(&mut self) {
        if !self.rows_dirty {
            return;
        }
        let started = Instant::now();
        // id → 下标一次建表（O(n)），避免逐行 `position` 退化为 O(n²)。
        let collected: Vec<usize> = {
            let mut index_of = std::collections::HashMap::with_capacity(self.apps.len());
            for (index, app) in self.apps.iter().enumerate() {
                index_of.insert(app.id.as_str(), index);
            }
            self.view
                .rows(&self.apps)
                .into_iter()
                .filter_map(|app| index_of.get(app.id.as_str()).copied())
                .collect()
        };
        self.visible = collected;
        self.last_query_ms = started.elapsed().as_secs_f64() * 1000.0;
        self.rows_dirty = false;
    }

    /// 当前可见行数。
    #[must_use]
    pub fn visible_len(&self) -> usize {
        self.visible.len()
    }

    /// 第 `row` 行的条目引用。
    #[must_use]
    pub fn app_at(&self, row: usize) -> Option<&InstalledApp> {
        self.visible.get(row).and_then(|index| self.apps.get(*index))
    }

    /// 空状态：有行时 `Entries`，否则 `NoMatch`。
    #[must_use]
    pub fn empty_state(&self) -> EmptyState {
        if self.visible.is_empty() {
            EmptyState::NoMatch
        } else {
            EmptyState::Entries
        }
    }

    /// 空列表原因是否由搜索词造成（决定空态文案与按钮）。
    #[must_use]
    pub fn empty_by_query(&self) -> bool {
        !self.view.query().is_empty()
    }

    /// 分组全量条目数（不含搜索词与筛选开关，AC-01-2/AC-02-2）。
    #[must_use]
    pub fn group_total(&self, group: AppGroup) -> usize {
        self.apps.iter().filter(|app| app.group == group).count()
    }

    /// 当前可见行的合计大小（未知大小不计）。
    #[must_use]
    pub fn visible_size_bytes(&self) -> u64 {
        self.visible
            .iter()
            .filter_map(|index| self.apps.get(*index))
            .filter_map(|app| app.size_bytes)
            .sum()
    }

    /// 当前可见行中大小为估算值的条目数（状态栏「估算 N 项」）。
    #[must_use]
    pub fn visible_estimated(&self) -> usize {
        self.visible
            .iter()
            .filter_map(|index| self.apps.get(*index))
            .filter(|app| app.size_is_estimated)
            .count()
    }

    /// 选择集合计大小。
    #[must_use]
    pub fn selection_size_bytes(&self) -> u64 {
        self.selected_apps()
            .iter()
            .filter_map(|app| app.size_bytes)
            .sum()
    }

    /// 选择集的分组分布（详情面板多选汇总）。
    #[must_use]
    pub fn selection_group_counts(&self) -> Vec<(AppGroup, usize)> {
        let selected = self.selected_apps();
        GROUP_ORDER
            .iter()
            .map(|group| {
                (
                    *group,
                    selected.iter().filter(|app| app.group == *group).count(),
                )
            })
            .filter(|(_, count)| *count > 0)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use uninstaller_core::types::group::AppGroup;

    use super::AppState;
    use crate::test_fixture::sample_apps;

    #[test]
    fn rows_follow_query_and_group() {
        let mut state = AppState::with_apps(sample_apps());
        state.ensure_rows();
        let total = state.visible_len();
        assert!(total >= 3);
        state.set_query("zzz-not-exists");
        state.ensure_rows();
        assert_eq!(state.visible_len(), 0);
        assert!(state.empty_by_query());
        state.clear_query();
        state.set_group(AppGroup::Store);
        state.ensure_rows();
        assert!(state.visible.iter().all(|i| state.apps[*i].group == AppGroup::Store));
    }

    #[test]
    fn sizes_and_estimates_are_aggregated() {
        let mut state = AppState::with_apps(sample_apps());
        state.ensure_rows();
        assert!(state.visible_size_bytes() > 0);
        assert_eq!(state.visible_estimated(), 1);
    }
}
