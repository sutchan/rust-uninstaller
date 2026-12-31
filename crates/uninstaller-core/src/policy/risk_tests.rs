// crates/uninstaller-core/src/policy/risk_tests.rs v0.1.0
//! 风险分级判定表单测（docs/DATA-MODEL.md §3.3 六条规则与 §3.4 默认勾选式）。

use super::risk::{classify, default_selected, is_system_tier, RiskInput, RiskVerdict};
use crate::types::cleanup::{CleanupKind, CleanupOrigin, RiskLevel};

#[test]
fn protected_hit_is_critical_and_locked() {
    let mut input = RiskInput::new(
        CleanupKind::File,
        CleanupOrigin::Traced,
        r"c:\windows\system32\x.dll",
    );
    input.protected_hit = true;
    let v = classify(&input);
    assert_eq!(v.risk, RiskLevel::Critical);
    assert!(v.locked);
    assert_eq!(v.rule_id, "risk.protected-hit");
    assert!(!v.default_selected());
    assert!(!v.requires_name_confirmation());
}

#[test]
fn user_exclusion_is_protected_hit_critical_and_locked() {
    // 对照：同一目标在未命中用户排除时，追踪记录精确命中走规则 4（safe 且未锁定、默认勾选）
    let base = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"d:\app\a.dll");
    let before = classify(&base);
    assert_eq!(before.risk, RiskLevel::Safe);
    assert_eq!(before.rule_id, "risk.traced-exact");
    assert!(!before.locked);
    assert!(before.default_selected());

    // 其余条件不变、仅 user_exclusion_hit=true → 命中规则 1：critical + locked
    // （docs/DATA-MODEL.md §3.3 规则 1、§3.4 locked 语义）
    let mut input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"d:\app\a.dll");
    input.user_exclusion_hit = true;
    let v = classify(&input);
    assert_eq!(v.risk, RiskLevel::Critical);
    assert!(v.locked);
    assert_eq!(v.rule_id, "risk.protected-hit");
    assert!(!v.default_selected());
    assert!(!v.requires_name_confirmation());
}

#[test]
fn service_and_driver_are_system_tier_critical_not_locked() {
    let v = classify(&RiskInput::new(
        CleanupKind::Service,
        CleanupOrigin::Heuristic,
        "acmesvc",
    ));
    assert_eq!(v.risk, RiskLevel::Critical);
    assert!(!v.locked);
    assert_eq!(v.rule_id, "risk.system-tier");
    assert!(v.requires_name_confirmation());
    assert!(is_system_tier(
        CleanupKind::ScheduledTask,
        r"\microsoft\windows\foo"
    ));
    assert!(!is_system_tier(CleanupKind::ScheduledTask, r"\acme\update"));
}

#[test]
fn system_com_and_user_choice_are_system_tier() {
    assert!(is_system_tier(
        CleanupKind::ComObject,
        r"c:\windows\system32\shell32.dll"
    ));
    assert!(is_system_tier(
        CleanupKind::RegistryKey,
        r"hkcu\software\microsoft\windows\currentversion\explorer\fileexts\.txt\userchoice"
    ));
    assert!(!is_system_tier(
        CleanupKind::RegistryKey,
        r"hkcu\software\acme\app"
    ));
}

#[test]
fn shared_or_fuzzy_is_caution() {
    let mut input = RiskInput::new(
        CleanupKind::File,
        CleanupOrigin::Heuristic,
        r"c:\programdata\x.dat",
    );
    input.shared_location = true;
    let v = classify(&input);
    assert_eq!(v.risk, RiskLevel::Caution);
    assert_eq!(v.rule_id, "risk.shared-or-fuzzy");
    input.shared_location = false;
    input.fuzzy_match = true;
    assert_eq!(classify(&input).rule_id, "risk.shared-or-fuzzy");
}

#[test]
fn traced_resolved_record_is_safe() {
    let v = classify(&RiskInput::new(
        CleanupKind::File,
        CleanupOrigin::Traced,
        r"d:\app\a.dll",
    ));
    assert_eq!(v.risk, RiskLevel::Safe);
    assert_eq!(v.rule_id, "risk.traced-exact");
    assert!(v.default_selected());
}

#[test]
fn unresolved_trace_falls_through_to_heuristic_rules() {
    let mut input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"d:\app\a.dll");
    input.resolved = false;
    input.in_target_install_path = true;
    input.exact_identity = true;
    let v = classify(&input);
    assert_eq!(v.rule_id, "risk.install-path-exact");
    input.in_target_install_path = false;
    let v2 = classify(&input);
    assert_eq!(v2.risk, RiskLevel::Caution);
    assert_eq!(v2.rule_id, "risk.heuristic-other");
}

#[test]
fn install_path_exact_is_safe_but_requires_exact_identity() {
    let mut input = RiskInput::new(
        CleanupKind::RegistryKey,
        CleanupOrigin::Heuristic,
        r"hkcu\software\acme",
    );
    input.in_target_install_path = true;
    input.exact_identity = true;
    assert_eq!(classify(&input).rule_id, "risk.install-path-exact");
    input.exact_identity = false;
    assert_eq!(classify(&input).rule_id, "risk.heuristic-other");
}

#[test]
fn heuristic_other_is_caution_not_selected_by_default() {
    let v = classify(&RiskInput::new(
        CleanupKind::Shortcut,
        CleanupOrigin::Heuristic,
        r"c:\users\a\desktop\x.lnk",
    ));
    assert_eq!(v.risk, RiskLevel::Caution);
    assert!(!v.locked);
    assert!(!v.default_selected());
}

#[test]
fn default_selection_formula_matches_data_model() {
    assert!(default_selected(RiskLevel::Safe, false));
    assert!(!default_selected(RiskLevel::Safe, true));
    assert!(!default_selected(RiskLevel::Caution, false));
    assert!(!default_selected(RiskLevel::Critical, false));
    let locked_safe = RiskVerdict {
        risk: RiskLevel::Safe,
        locked: true,
        rule_id: "risk.protected-hit",
    };
    assert!(!locked_safe.default_selected());
}
