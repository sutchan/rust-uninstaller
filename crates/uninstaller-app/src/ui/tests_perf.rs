// crates/uninstaller-app/src/ui/tests_perf.rs v0.1.0
//! 搜索呈现耗时预算用例（`docs/QA-PLAN.md` §6.18 TC-PERF-004，T12/T11 判据）。
//!
//! dev 与 release 的预算不同：`dev` 只作 ≤400ms 退步护栏，release 才按 100ms 验收。

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

use crate::test_fixture::many_apps;

use super::tests_ui::{harness, serialize};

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
