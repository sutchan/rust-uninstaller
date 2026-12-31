// crates/uninstaller-core/src/scan/tests_d7.rs v0.1.0
//! D7 `partial_path` 落位单测：`resolved=false → risk >= caution && selected=false`，
//! 且不计入 `totals.selected`（对应 `docs/TASKS.md` T09/T10 与 §7 D7 待登记 TC）。

#![allow(clippy::unwrap_used)]

use crate::provider::records::{RawAppRecord, StoreScanOutcome};
use crate::types::app::InstalledApp;
use crate::types::cleanup::{CleanupOrigin, RiskLevel};
use crate::types::group::{AppSource, AppSourceKind};
use crate::types::trace::TraceRecord;
use crate::types::trace_enums::{TraceOp, TraceRole, TraceTarget};

use super::cleanup::{
    cleanup_item_from_trace, escalate_partial_path, selection_totals, RiskContext,
};
use super::pipeline::ScanPipeline;
use super::{ScanConfig, ScanResult};
use crate::policy::risk::{RiskInput, RiskVerdict};

fn owner_app() -> InstalledApp {
    let rec = RawAppRecord {
        source: Some(AppSource::new(
            AppSourceKind::RegistryUninstall64,
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{D7}",
            false,
        )),
        display_name: "D7 Sample App".to_string(),
        publisher: "Contoso".to_string(),
        display_version: String::new(),
        install_location: r"c:\program files\d7 sample app".to_string(),
        uninstall_command: String::new(),
        quiet_uninstall_command: String::new(),
        modify_command: String::new(),
        product_code: String::new(),
        install_date: String::new(),
        estimated_size_kb: None,
        system_component: false,
        no_remove: false,
        no_modify: false,
        hidden: false,
        url_info_about: String::new(),
        url_update_info: String::new(),
        url_help: String::new(),
        architecture: crate::types::app::AppArch::X64,
        is_appx: false,
    };
    ScanPipeline::new(ScanConfig::default())
        .stage_a(&[rec], &StoreScanOutcome::default())
        .apps
        .remove(0)
}

fn trace(record_id: &str, path: &str, resolved: bool) -> TraceRecord {
    TraceRecord {
        record_id: record_id.to_string(),
        session_id: "session-d7".to_string(),
        seq: 1,
        ts: 0,
        ts_ms: 0,
        op: TraceOp::Write,
        target: TraceTarget::File,
        path: path.to_string(),
        value_name: None,
        old_path: None,
        pid: 1234,
        tid: 1234,
        process_name: Some("setup.exe".to_string()),
        parent_id: None,
        role: TraceRole::RootInstaller,
        resolved,
        resolved_partial: !resolved,
    }
}

#[test]
fn partial_path_item_is_caution_and_not_selected_by_default() {
    let owner = owner_app();
    let partial = trace("rec-partial", "C:\\Users\\??\\rel\\leftover.dll", false);
    let exact = trace(
        "rec-exact",
        "C:\\Program Files\\D7 Sample App\\leftover.dll",
        true,
    );
    let ctx = RiskContext {
        in_target_install_path: true,
        exact_identity: true,
        ..RiskContext::default()
    };
    let item_partial = cleanup_item_from_trace(&partial, &owner, &ctx);
    let item_exact = cleanup_item_from_trace(&exact, &owner, &ctx);

    assert_eq!(item_partial.origin, CleanupOrigin::Traced);
    assert!(
        item_partial.risk >= RiskLevel::Caution,
        "partial_path 须 risk >= caution"
    );
    assert!(!item_partial.selected, "partial_path 默认不勾选");
    assert!(
        !item_partial.locked,
        "partial_path 允许人工勾选并走等级 2 确认"
    );
    assert_eq!(item_partial.rule_id, "risk.partial-path");
    assert_eq!(item_exact.risk, RiskLevel::Safe, "已还原精确命中仍为 safe");
    assert!(item_exact.selected, "safe 项默认勾选");
    assert_eq!(item_exact.rule_id, "risk.traced-exact");

    let totals = selection_totals(&[item_partial, item_exact]);
    assert_eq!(totals.total, 2);
    assert_eq!(totals.selected, 1, "partial_path 不计入 totals.selected");
}

#[test]
fn partial_path_on_protected_target_keeps_critical_locked() {
    let owner = owner_app();
    let partial = trace("rec-protected", r"c:\windows\system32\evil.dll", false);
    let ctx = RiskContext {
        protected_hit: true,
        ..RiskContext::default()
    };
    let item = cleanup_item_from_trace(&partial, &owner, &ctx);
    assert_eq!(item.risk, RiskLevel::Critical);
    assert!(item.locked);
    assert!(!item.selected);
    assert_eq!(selection_totals(&[item]).selected, 0);
}

#[test]
fn escalate_partial_path_never_downgrades_higher_risk() {
    let safe = RiskVerdict {
        risk: RiskLevel::Safe,
        locked: false,
        rule_id: "risk.traced-exact",
    };
    assert_eq!(escalate_partial_path(safe).risk, RiskLevel::Caution);
    let critical = RiskVerdict {
        risk: RiskLevel::Critical,
        locked: true,
        rule_id: "risk.protected-hit",
    };
    let escalated = escalate_partial_path(critical);
    assert_eq!(escalated.risk, RiskLevel::Critical);
    assert!(escalated.locked);
    // 复查底层 classify 对 resolved=false 的判定路径
    let input = RiskInput::new(
        crate::types::cleanup::CleanupKind::File,
        CleanupOrigin::Traced,
        "c:\\temp\\x.dll",
    );
    let verdict = escalate_partial_path(crate::policy::risk::classify(&RiskInput {
        resolved: false,
        ..input
    }));
    assert!(verdict.risk >= RiskLevel::Caution);
}

#[test]
fn stage_b_builds_cleanup_items_and_selection_totals() {
    let mut result = ScanResult::default();
    let owner = owner_app();
    result.apps.push(owner.clone());
    let partial = trace("rec-stage-b", "relative\\unknown.dll", false);
    let pipeline = ScanPipeline::new(ScanConfig::default());
    pipeline.stage_b(
        &mut result,
        &[],
        &[partial],
        &RiskContext::default(),
        &|_| Err(crate::types::app::SizeUnavailable::PathMissing),
    );
    assert_eq!(result.cleanup_items.len(), 1);
    assert_eq!(result.cleanup_items[0].owner_app_id, owner.id);
    assert!(result.cleanup_items[0].risk >= RiskLevel::Caution);
    assert_eq!(result.selection.total, 1);
    assert_eq!(result.selection.selected, 0);
}
