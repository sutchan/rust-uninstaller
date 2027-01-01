// crates/uninstaller-core/src/search/view_rows.rs v0.1.0
//! 视图模型的行输出：筛选 → 搜索 → 排序（T11；AC-02-1/AC-02-2/AC-02-4）。
//!
//! 两种排序口径：
//! - 搜索词为空：按 `SortState`（名称/大小/安装日期/更新日期）排序，完全由用户偏好决定；
//! - 搜索词非空：先按匹配得分降序（相关度），同分再按 `SortState` 兜底——
//!   相关度优先才能保证 `vscode` 这类缩写命中排在同分噪声之前。

use crate::types::app::InstalledApp;

use super::filter::{filter_apps, search};
use super::sort::compare_apps;
use super::view::{EmptyState, ListView};

impl ListView {
    /// 当前搜索词与筛选下应显示的条目（借用原切片，已排序；不克隆条目）。
    #[must_use]
    pub fn rows<'a>(&self, apps: &'a [InstalledApp]) -> Vec<&'a InstalledApp> {
        let state = self.sort();
        if self.query().is_empty() {
            let mut rows = filter_apps(apps, self.filter());
            rows.sort_by(|a, b| compare_apps(a, b, state));
            return rows;
        }
        let mut hits = search(apps, self.filter(), self.query().normalized());
        hits.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| compare_apps(a.app, b.app, state))
        });
        hits.into_iter().map(|hit| hit.app).collect()
    }

    /// 空状态判定（供界面显示「无匹配 + 清空搜索」）。
    #[must_use]
    pub fn empty_state(&self, apps: &[InstalledApp]) -> EmptyState {
        if self.rows(apps).is_empty() {
            EmptyState::NoMatch
        } else {
            EmptyState::Entries
        }
    }

    /// 当前分组全量条目数（不含搜索词与筛选开关；即 Esc 清空后恢复的列表长度）。
    #[must_use]
    pub fn group_total(&self, apps: &[InstalledApp]) -> usize {
        let group = self.group();
        apps.iter().filter(|app| app.group == group).count()
    }
}
