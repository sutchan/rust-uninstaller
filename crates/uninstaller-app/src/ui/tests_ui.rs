// crates/uninstaller-app/src/ui/tests_ui.rs v0.1.1
//! kittest 查询型断言（`docs/QA-PLAN.md` §3.6，非阻断判据；T12）。
//!
//! 用例只用语义标签（accesskit）操作界面，不读内部字段来"作弊"：
//! 先与界面交互，再断言状态与列表中可被查询到的内容。

use egui::accesskit::Role;
use egui::Key;
use egui_kittest::{kittest::Queryable, Harness};
use uninstaller_core::types::app::InstalledApp;
use uninstaller_core::types::config_view::SortDirection;
use uninstaller_core::types::group::AppGroup;

use crate::app::UiApp;
use crate::test_fixture::{many_apps, sample_apps};

/// egui/eframe 的字体图集与 accesskit 树按进程共享，多个 harness 并行会触发堆损坏
/// （`STATUS_HEAP_CORRUPTION`），因此 kittest 用例在内部分串行执行。
static HARNESS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 取串行锁；前一个用例 panic 导致的毒化直接忽略。
fn serialize() -> std::sync::MutexGuard<'static, ()> {
    HARNESS_LOCK
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

/// 构造带上中文字体与夹具条目的无窗口 harness（调用方需先 `serialize()`）。
fn harness(apps: Vec<InstalledApp>) -> Harness<'static, UiApp> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1200.0, 800.0))
        .build_eframe(move |cc| {
            crate::ui::fonts::install(&cc.egui_ctx);
            UiApp::offline(apps)
        });
    harness.run();
    harness
}

#[test]
fn first_screen_renders_shell_parts() {
    let _guard = serialize();
    let mut harness = harness(sample_apps());
    harness.run();
    harness.get_by_label("Example Studio 2026");
    harness.get_by_label_contains("Program Name");
    harness.get_by_label_contains("Installed On");
    harness.get_by_label_contains("全部");
    harness.get_by_label_contains("Apps (2)");
    harness.get_by_label_contains("共 2 项");
    // 页脚版本只出现一次（`app-version-footer` 与详情 `app-version` 不得重复）。
    assert_eq!(harness.query_all_by_label_contains("build ").count(), 1);
}

#[test]
fn typing_in_search_box_filters_rows() {
    let _guard = serialize();
    let mut harness = harness(sample_apps());
    harness.run();
    harness.get_by_role(Role::TextInput).focus();
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("notes");
    harness.run();

    assert_eq!(harness.state().state.query_buffer, "notes");
    assert_eq!(harness.state().state.visible_len(), 1);
    assert!(harness.query_by_label("Example Studio 2026").is_none());
    harness.get_by_label("Contoso Notes");
}

#[test]
fn escape_clears_query_and_restores_group_list() {
    let _guard = serialize();
    let mut harness = harness(sample_apps());
    harness.run();
    harness.get_by_role(Role::TextInput).focus();
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("notes");
    harness.run();
    assert_eq!(harness.state().state.visible_len(), 1);

    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().state.query_buffer.is_empty());
    assert_eq!(
        harness.state().state.visible_len(),
        2,
        "Esc 恢复当前分组全量"
    );
    harness.get_by_label("Example Studio 2026");
}

#[test]
fn sort_header_click_toggles_direction() {
    let _guard = serialize();
    let mut harness = harness(sample_apps());
    harness.run();
    assert_eq!(
        harness.state().state.view.sort().direction,
        SortDirection::Ascending
    );
    harness.get_by_label_contains("Program Name").click();
    harness.run();
    assert_eq!(
        harness.state().state.view.sort().direction,
        SortDirection::Descending
    );
    assert_eq!(
        harness.state().state.config.sorting.direction,
        SortDirection::Descending
    );
}

#[test]
fn group_switcher_limits_rows_and_keeps_query() {
    let _guard = serialize();
    let mut harness = harness(sample_apps());
    harness.run();
    harness
        .get_by_label_contains("Microsoft Store Apps (1)")
        .click();
    harness.run();
    assert_eq!(harness.state().state.view.group(), AppGroup::Store);
    assert_eq!(harness.state().state.visible_len(), 1);
    harness.get_by_label("Store Photos");

    harness.get_by_label_contains("Apps (2)").click();
    harness.run();
    assert_eq!(harness.state().state.view.group(), AppGroup::Apps);
    assert_eq!(harness.state().state.visible_len(), 2);
}

#[test]
fn selecting_row_updates_detail_panel() {
    let _guard = serialize();
    let mut harness = harness(sample_apps());
    harness.run();
    harness.get_by_label("Example Studio 2026").click();
    harness.run();
    assert_eq!(harness.state().state.selection, vec!["a1".to_string()]);
    // 版本字段（`app-version`）与来源键字段同时出现。
    harness.get_by_label_contains("1.2.3");
    harness.get_by_label_contains("HKLM\\SOFTWARE");
    let selected_labels = harness.query_all_by_label_contains("已选 1 项").count();
    assert!(selected_labels > 0, "状态栏与筛选栏应显示已选 1 项");
}

#[test]
fn detail_fields_match_data_source_and_mark_estimated_size() {
    let _guard = serialize();
    let mut harness = harness(sample_apps());
    harness.run();
    // 选「Contoso Notes」：夹具里它是 `size_is_estimated = true` 的条目。
    harness.get_by_label("Contoso Notes").click();
    harness.run();

    let (version, size) = {
        let app = harness
            .state()
            .state
            .single_selected()
            .expect("详情面板应处于单选态");
        (
            crate::ui::format::version_text(app),
            crate::ui::format::size_text(app),
        )
    };
    assert_eq!(version, "1.2.3", "`app-version` 必须等于数据源版本");
    assert!(
        size.starts_with('\u{2248}'),
        "估算大小必须带 ≈ 标记，实际 {size}"
    );

    // 三个字段都真实渲染在详情面板里（AC-03-3：详情字段与数据源一致）。
    harness.get_by_label("1.2.3");
    harness.get_by_label("Example Corp");
    harness.get_by_label(r"C:\Program Files\Example Studio");
    harness.get_by_label(&size);
}

#[test]
fn search_presentation_stays_within_budget() {
    let _guard = serialize();
    let mut harness = harness(many_apps(10_000));
    harness.run();
    harness.get_by_role(Role::TextInput).focus();
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("app 0042");
    harness.run();
    let elapsed = harness.state().state.last_query_ms;
    let budget = if cfg!(debug_assertions) { 400.0 } else { 100.0 };
    println!(
        "profile={} SEARCH_10K_PRESENT_MS={elapsed:.1} budget={budget}",
        if cfg!(debug_assertions) {
            "dev"
        } else {
            "release"
        }
    );
    assert!(elapsed > 0.0, "搜索计时必须被采集");
    assert!(
        elapsed <= budget,
        "10k 搜索呈现 {elapsed:.1}ms 超出预算 {budget}ms"
    );
}
