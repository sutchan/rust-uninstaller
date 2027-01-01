// crates/uninstaller-core/src/search/tests_sort.rs v0.1.0
//! 排序用例：四字段×双方向、未知值恒排末尾、同键确定性兜底（AC-02-3 核心口径）。

use crate::types::config_view::{SortDirection, SortField, SortState};
use crate::types::group::AppGroup;

use super::sort::{compare_apps, sort_apps, sorted_indices};
use super::testkit::{make_app, set_install_date, set_size, set_update_date};

fn state(field: SortField, direction: SortDirection) -> SortState {
    SortState { field, direction }
}

fn ids_of(apps: &[crate::types::app::InstalledApp]) -> Vec<String> {
    apps.iter().map(|app| app.id.clone()).collect()
}

#[test]
fn size_sort_ascending_and_descending_keep_unknown_last() {
    let mut small = make_app("a-small", "Small", AppGroup::Apps);
    set_size(&mut small, 1_024);
    let mut large = make_app("a-large", "Large", AppGroup::Apps);
    set_size(&mut large, 9_024);
    let unknown = make_app("a-unknown", "Unknown", AppGroup::Apps);

    let mut apps = vec![unknown.clone(), small.clone(), large.clone()];
    sort_apps(&mut apps, state(SortField::Size, SortDirection::Ascending));
    assert_eq!(ids_of(&apps), ["a-small", "a-large", "a-unknown"]);

    sort_apps(&mut apps, state(SortField::Size, SortDirection::Descending));
    assert_eq!(ids_of(&apps), ["a-large", "a-small", "a-unknown"]);
}

#[test]
fn date_sorts_use_none_last_and_respect_direction() {
    let mut old = make_app("a-old", "Old", AppGroup::Apps);
    set_install_date(&mut old, 1_000);
    set_update_date(&mut old, 5_000);
    let mut new = make_app("a-new", "New", AppGroup::Apps);
    set_install_date(&mut new, 9_000);
    set_update_date(&mut new, 1_000);
    let unknown = make_app("a-unknown", "Unknown", AppGroup::Apps);

    let mut apps = vec![old, new, unknown];
    sort_apps(
        &mut apps,
        state(SortField::InstallDate, SortDirection::Ascending),
    );
    assert_eq!(ids_of(&apps), ["a-old", "a-new", "a-unknown"]);
    sort_apps(
        &mut apps,
        state(SortField::InstallDate, SortDirection::Descending),
    );
    assert_eq!(ids_of(&apps), ["a-new", "a-old", "a-unknown"]);
    sort_apps(
        &mut apps,
        state(SortField::UpdateDate, SortDirection::Descending),
    );
    assert_eq!(ids_of(&apps), ["a-old", "a-new", "a-unknown"]);
}

#[test]
fn name_sort_is_case_insensitive_and_ties_break_by_id() {
    let apps = vec![
        make_app("a-3", "beta", AppGroup::Apps),
        make_app("a-2", "Alpha", AppGroup::Apps),
        make_app("a-1", "Alpha", AppGroup::Apps),
    ];
    let ascending = sorted_indices(&apps, state(SortField::Name, SortDirection::Ascending));
    let ordered: Vec<&str> = ascending.iter().map(|idx| apps[*idx].id.as_str()).collect();
    assert_eq!(ordered, ["a-1", "a-2", "a-3"]);
    // 同键兜底不受方向影响：同为 Alpha 时恒按 id 升序
    assert_eq!(
        compare_apps(
            &apps[2],
            &apps[1],
            state(SortField::Name, SortDirection::Descending)
        ),
        std::cmp::Ordering::Less
    );
}

#[test]
fn sorted_indices_matches_in_place_sort_for_all_fields() {
    let mut apps = vec![
        make_app("a-1", "Zeta", AppGroup::Apps),
        make_app("a-2", "Alpha", AppGroup::Apps),
        make_app("a-3", "Mid", AppGroup::Apps),
    ];
    set_size(&mut apps[0], 3);
    set_size(&mut apps[1], 1);
    for field in [
        SortField::Name,
        SortField::Size,
        SortField::InstallDate,
        SortField::UpdateDate,
    ] {
        for direction in [SortDirection::Ascending, SortDirection::Descending] {
            let expected: Vec<String> = sorted_indices(&apps, state(field, direction))
                .into_iter()
                .map(|idx| apps[idx].id.clone())
                .collect();
            let mut in_place = apps.clone();
            sort_apps(&mut in_place, state(field, direction));
            assert_eq!(
                ids_of(&in_place),
                expected,
                "{field:?}/{direction:?} 两入口须一致"
            );
        }
    }
}
