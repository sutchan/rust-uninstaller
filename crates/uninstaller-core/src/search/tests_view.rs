// crates/uninstaller-core/src/search/tests_view.rs v0.1.0
//! 视图模型用例：Esc 清空恢复分组列表、筛选开关、切分组记忆、排序/列宽持久化
//! （AC-02-2、AC-02-3、TC-SEARCH-004）。

use crate::config::parse_config_json;
use crate::types::config::AppConfig;
use crate::types::config_view::{SortDirection, SortField, SortState};
use crate::types::group::AppGroup;

use super::testkit::{make_app, set_size};
use super::view::{ColumnKind, EmptyState, ListView, MIN_COLUMN_PX};

fn sample_apps() -> Vec<crate::types::app::InstalledApp> {
    let mut studio = make_app("a-1", "Ru Qa Studio", AppGroup::Apps);
    set_size(&mut studio, 2_048);
    let mut player = make_app("a-2", "Ru Qa Player", AppGroup::Apps);
    set_size(&mut player, 1_024);
    let mut traced = make_app("a-3", "Ru Qa Traced", AppGroup::Apps);
    traced.traced = true;
    traced.recent_install = true;
    vec![
        studio,
        player,
        traced,
        make_app("s-1", "Ru Qa Service", AppGroup::System),
    ]
}

#[test]
fn ac02_2_escape_clears_query_and_restores_group_list() {
    let apps = sample_apps();
    let mut view = ListView::new(AppGroup::Apps);
    view.set_query("studio");
    assert_eq!(view.rows(&apps).len(), 1);

    assert!(view.clear_query(), "有搜索词时 Esc 应判定为已清空");
    assert_eq!(view.rows(&apps).len(), view.group_total(&apps));
    assert_eq!(view.rows(&apps).len(), 3, "只恢复当前分组，不混入 System");
    assert!(!view.clear_query(), "第二次 Esc 不应再报告清空");
}

#[test]
fn tc_search_004_filters_and_group_switch_keep_query_and_sort() {
    let apps = sample_apps();
    let mut view = ListView::new(AppGroup::Apps);
    view.set_query("ru");
    view.set_traced_only(true);
    assert_eq!(
        view.rows(&apps).len(),
        1,
        "仅追踪筛选须排除无追踪记录的条目"
    );
    assert_eq!(view.rows(&apps)[0].id, "a-3");
    view.set_traced_only(false);
    view.set_recent_only(true);
    assert_eq!(view.rows(&apps).len(), 1);
    assert_eq!(view.rows(&apps)[0].id, "a-3");
    view.set_recent_only(false);

    view.set_sort(SortState {
        field: SortField::Size,
        direction: SortDirection::Descending,
    });
    view.set_group(AppGroup::System);
    assert_eq!(view.query().raw, "ru", "切分组须保留搜索词");
    assert_eq!(view.sort().field, SortField::Size, "切分组须保留排序");
    assert_eq!(view.group(), AppGroup::System);
    assert_eq!(view.rows(&apps).len(), 1);
    assert_eq!(view.rows(&apps)[0].id, "s-1");
}

#[test]
fn empty_state_reports_no_match_and_matches_on_hit() {
    let apps = sample_apps();
    let mut view = ListView::new(AppGroup::Apps);
    assert_eq!(view.empty_state(&apps), EmptyState::Entries);
    view.set_query("photoshop");
    assert_eq!(view.empty_state(&apps), EmptyState::NoMatch);
}

#[test]
fn ac02_3_sort_and_column_width_survive_config_roundtrip() {
    let mut config = AppConfig::default();
    let mut view = ListView::from_config(&config, AppGroup::Apps);
    view.toggle_sort(SortField::Size);
    view.toggle_sort(SortField::Size);
    assert_eq!(
        view.sort(),
        SortState {
            field: SortField::Size,
            direction: SortDirection::Descending
        }
    );
    view.set_column_px(ColumnKind::Name, 250.0);
    view.persist_into(&mut config);

    let json = serde_json::to_string(&config).expect("配置序列化");
    let parsed = parse_config_json(&json).expect("配置回解析");
    assert!(
        parsed.issues.is_empty(),
        "持久化字段不应触发回退: {:?}",
        parsed.issues
    );
    assert_eq!(parsed.config.sorting, view.sort());
    assert!((parsed.config.columns.name_px - 250.0).abs() < f32::EPSILON);

    let restored = ListView::from_config(&parsed.config, AppGroup::Apps);
    assert_eq!(restored.sort(), view.sort());
    assert_eq!(restored.columns(), view.columns());
}

#[test]
fn column_width_is_clamped_to_minimum_and_toggle_sort_switches_field() {
    let mut view = ListView::new(AppGroup::Apps);
    assert!((view.set_column_px(ColumnKind::Size, 10.0) - MIN_COLUMN_PX).abs() < f32::EPSILON);
    assert!((view.columns().size_px - MIN_COLUMN_PX).abs() < f32::EPSILON);
    assert!(
        (view.set_column_px(ColumnKind::Installed, f32::NAN) - MIN_COLUMN_PX).abs() < f32::EPSILON
    );

    let state = view.toggle_sort(SortField::UpdateDate);
    assert_eq!(state.field, SortField::UpdateDate);
    assert_eq!(state.direction, SortDirection::Ascending, "跨列切换取升序");
    let state = view.toggle_sort(SortField::UpdateDate);
    assert_eq!(
        state.direction,
        SortDirection::Descending,
        "同列再点翻转方向"
    );
}
