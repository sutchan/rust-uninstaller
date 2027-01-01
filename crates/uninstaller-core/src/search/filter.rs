// crates/uninstaller-core/src/search/filter.rs v0.1.0
//! 分组内搜索与筛选（FR-02、AC-02-4）。
//!
//! 「不误命中其他分组」的实现方式：候选集在进入搜索前已按 [`Filter::group`] 过滤，
//! 匹配只在本组条目内进行，得分不跨组比较（跨组排序在 UI 分组视图内无意义）。

use crate::types::group::AppGroup;
use crate::types::InstalledApp;

use super::fuzzy::Matcher;

/// 筛选条件（分组 / 仅追踪 / 仅最近安装）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    /// 仅匹配该分组（`None` 表示全部分组，用于导出/批量场景）。
    pub group: Option<AppGroup>,
    /// 仅 `traced == true` 的条目。
    pub traced_only: bool,
    /// 仅 `recent_install == true` 的条目。
    pub recent_only: bool,
}

/// 单条命中结果（供 UI 排序与断言的轻量视图）。
#[derive(Clone, Debug)]
pub struct SearchHit<'a> {
    /// 命中的条目（借用原切片）。
    pub app: &'a InstalledApp,
    /// 匹配得分（越大越靠前）。
    pub score: u32,
}

/// 单条条目是否通过筛选（分组 / 仅追踪 / 仅最近安装）。
#[must_use]
pub fn passes(app: &InstalledApp, filter: &Filter) -> bool {
    if let Some(group) = filter.group {
        if app.group != group {
            return false;
        }
    }
    if filter.traced_only && !app.traced {
        return false;
    }
    if filter.recent_only && !app.recent_install {
        return false;
    }
    true
}

/// 仅按筛选条件取候选集（不带搜索词；`docs/TASKS.md` T11 排序前取全集用）。
#[must_use]
pub fn filter_apps<'a>(apps: &'a [InstalledApp], filter: &Filter) -> Vec<&'a InstalledApp> {
    apps.iter().filter(|app| passes(app, filter)).collect()
}

/// 在筛选后的集合内做模糊搜索，返回按「得分降序 → 名称升序 → id 升序」稳定排序的结果。
///
/// 搜索字段：显示名（原始与归一化）、发布者、安装路径、脱敏命令摘要——
/// 与 `docs/DATA-MODEL.md` 的列表字段一致；不搜索 `uninstall_command` 原文（脱敏红线）。
#[must_use]
pub fn search<'a>(apps: &'a [InstalledApp], filter: &Filter, query: &str) -> Vec<SearchHit<'a>> {
    let matcher = Matcher::new(query);
    let mut hits: Vec<SearchHit<'a>> = Vec::new();
    for app in apps {
        if !passes(app, filter) {
            continue;
        }
        let extras = [
            app.publisher_norm
                .as_deref()
                .or(app.publisher.as_deref())
                .unwrap_or(""),
            app.install_location.as_deref().unwrap_or(""),
            app.uninstall_command_sanitized.as_deref().unwrap_or(""),
        ];
        if let Some(score) = matcher.score(&app.display_name_norm, &extras) {
            hits.push(SearchHit { app, score });
        }
    }
    // 稳定排序：得分降序 → 归一化名称升序 → id 升序（保证重复调用结果一致）
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.app.display_name_norm.cmp(&b.app.display_name_norm))
            .then_with(|| a.app.id.cmp(&b.app.id))
    });
    hits
}

/// 便捷入口：只返回命中的条目引用（按同一排序规则）。
#[must_use]
pub fn search_apps<'a>(
    apps: &'a [InstalledApp],
    filter: &Filter,
    query: &str,
) -> Vec<&'a InstalledApp> {
    search(apps, filter, query)
        .into_iter()
        .map(|hit| hit.app)
        .collect()
}
