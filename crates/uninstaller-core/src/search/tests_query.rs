// crates/uninstaller-core/src/search/tests_query.rs v0.1.0
//! 搜索词用例：缩写/空白/大小写容忍、全角零宽归一、超长截断（TC-SEARCH-001/005/006）。

use crate::types::group::AppGroup;

use super::testkit::{make_app, set_path, set_publisher};
use super::view::ListView;

#[test]
fn tc_search_001_abbreviation_and_spacing_hit_target_app_first() {
    let mut target = make_app("a1", "Visual Studio Code", AppGroup::Apps);
    set_publisher(&mut target, "Microsoft Corporation");
    let mut sibling = make_app("a2", "Visual Studio Code Insiders", AppGroup::Apps);
    set_publisher(&mut sibling, "Microsoft Corporation");
    let apps = vec![target, sibling, make_app("a3", "Notepad++", AppGroup::Apps)];

    let mut view = ListView::new(AppGroup::Apps);
    for query in ["vscode", "Visual  Studio Code", "VISUAL studio"] {
        view.set_query(query);
        let rows = view.rows(&apps);
        assert!(!rows.is_empty(), "查询 {query} 应有命中");
        assert_eq!(rows[0].id, "a1", "查询 {query} 应把精确目标排在首位");
    }
}

#[test]
fn tc_search_006_fullwidth_zero_width_and_multispace_query_still_hit() {
    let mut wechat = make_app("a1", "WeChat", AppGroup::Apps);
    set_publisher(&mut wechat, "Tencent");
    let apps = vec![wechat, make_app("s1", "WeChat Helper", AppGroup::System)];

    let mut view = ListView::new(AppGroup::Apps);
    for query in ["ＷＥＣＨＡＴ", "we\u{200b}chat", "  we   chat  "] {
        view.set_query(query);
        let rows = view.rows(&apps);
        assert_eq!(rows.len(), 1, "查询 {query} 只应命中当前分组条目");
        assert_eq!(rows[0].group, AppGroup::Apps);
    }
}

#[test]
fn tc_search_006_publisher_and_path_are_searchable() {
    let mut app = make_app("a1", "Ru Qa Studio", AppGroup::Apps);
    set_publisher(&mut app, "Acme Software");
    set_path(&mut app, "D:\\Program Files\\ru-qa-studio");
    let apps = vec![app];

    let mut view = ListView::new(AppGroup::Apps);
    for query in ["acme", "ru-qa-studio"] {
        view.set_query(query);
        assert_eq!(
            view.rows(&apps).len(),
            1,
            "查询 {query} 应命中发布者/安装路径"
        );
    }
}

#[test]
fn tc_search_005_overlong_query_is_truncated_and_still_matches() {
    let mut app = make_app("a1", "Ru Qa Studio", AppGroup::Apps);
    set_path(&mut app, "C:\\Apps\\ru-qa-studio");
    let apps = vec![app];

    let mut view = ListView::new(AppGroup::Apps);
    view.set_query(&"x".repeat(300));
    assert!(view.query().truncated);
    assert_eq!(view.query().raw.chars().count(), super::MAX_QUERY_CHARS);
    assert_eq!(view.empty_state(&apps), super::EmptyState::NoMatch);
}
