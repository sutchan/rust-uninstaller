// crates/uninstaller-core/src/search/tests_filter.rs v0.1.0
//! 模糊匹配与分组内搜索单测（FR-02、AC-02-4）。

use crate::types::app::InstalledApp;
use crate::types::group::{AppGroup, AppSource, AppSourceKind};

use super::filter::{search, search_apps, Filter};
use super::fuzzy::{fuzzy_match, fuzzy_match_fields};

/// 构造最小可用条目（其余字段取确定性缺省值）。
fn app(id: &str, name: &str, group: AppGroup, publisher: Option<&str>) -> InstalledApp {
    InstalledApp {
        id: id.to_string(),
        group,
        display_name: name.to_string(),
        display_name_norm: super::normalize::normalize_name(name),
        display_version: None,
        publisher: publisher.map(str::to_string),
        publisher_norm: publisher.map(super::normalize::normalize_name),
        install_date: None,
        update_date: None,
        size_bytes: None,
        size_is_estimated: false,
        size_unavailable_reason: None,
        install_location: None,
        uninstall_command: None,
        quiet_uninstall_command: None,
        uninstall_command_sanitized: None,
        modify_command: None,
        product_code: None,
        icon_cache_key: None,
        has_icon: false,
        system_component: false,
        no_remove: false,
        no_modify: false,
        hidden: false,
        traced: false,
        recent_install: false,
        forced_only: false,
        limited_access: false,
        registry_key_path: None,
        install_location_exists: false,
        homepage_url: None,
        help_url: None,
        sources: vec![AppSource::new(
            AppSourceKind::RegistryUninstall64,
            id,
            false,
        )],
        source_keys: vec![id.to_string()],
        is_appx: group == AppGroup::Store,
        architecture: None,
        scanned_at: 0,
    }
}

#[test]
fn fuzzy_tolerates_case_space_and_abbreviation() {
    assert!(fuzzy_match("visual studio", "Visual Studio Code").is_some());
    assert!(fuzzy_match("  VS   CODE ", "Visual Studio Code").is_some());
    assert!(fuzzy_match("vscode", "Visual Studio Code").is_some());
    assert!(fuzzy_match("微信", "微信").is_some());
    // 不相关查询不命中
    assert!(fuzzy_match("photoshop", "Visual Studio Code").is_none());
    // 词元按空白分词，顺序不限（"code studio" 两个词元都在候选内即命中）
    assert!(fuzzy_match("code studio", "Visual Studio Code").is_some());
    // 候选内不存在该子序列时不命中（末尾多出的 t 无法在 "code" 之后找到）
    assert!(fuzzy_match("vscodetool", "Visual Studio Code").is_none());
}

#[test]
fn fuzzy_scores_exact_substring_above_scattered_subsequence() {
    let exact = fuzzy_match("code", "code").unwrap_or(0);
    let partial = fuzzy_match("code", "c-o-d-e-app").unwrap_or(0);
    assert!(exact > partial);
    // 多字段匹配：发布者字段参与
    let score = fuzzy_match_fields("example", &["Example App", "Example Corp"]);
    assert!(score.is_some());
}

#[test]
fn search_does_not_hit_other_groups() {
    let mut apps = vec![
        app("a1", "Example App", AppGroup::Apps, Some("Example Corp")),
        app(
            "s1",
            "Example Update",
            AppGroup::System,
            Some("Microsoft Corporation"),
        ),
        app("h1", "Example Hidden", AppGroup::Hidden, None),
    ];
    apps[0].traced = true;
    let filter = Filter {
        group: Some(AppGroup::Apps),
        traced_only: false,
        recent_only: false,
    };
    let hits = search_apps(&apps, &filter, "example");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "a1");

    // 不限定分组时三个分组都能命中，但结果仍按得分/名称稳定排序
    let all = search_apps(&apps, &Filter::default(), "example");
    assert_eq!(all.len(), 3);

    // 仅追踪过滤
    let traced = search(
        &apps,
        &Filter {
            traced_only: true,
            ..Filter::default()
        },
        "example",
    );
    assert_eq!(traced.len(), 1);
    assert_eq!(traced[0].app.id, "a1");
}

#[test]
fn empty_query_returns_all_entries_in_group() {
    let apps = vec![
        app("a1", "Beta", AppGroup::Apps, None),
        app("a2", "Alpha", AppGroup::Apps, None),
    ];
    let filter = Filter {
        group: Some(AppGroup::Apps),
        ..Filter::default()
    };
    let hits = search_apps(&apps, &filter, "   ");
    assert_eq!(hits.len(), 2);
    // 空查询时得分相同（0），按归一化名称升序排列
    assert_eq!(hits[0].display_name, "Alpha");
    assert_eq!(hits[1].display_name, "Beta");
}
