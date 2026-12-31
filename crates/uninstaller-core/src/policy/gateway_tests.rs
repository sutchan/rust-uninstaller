// crates/uninstaller-core/src/policy/gateway_tests.rs v0.1.0
//! `PolicyGateway` 单测：保护命中、用户排除与执行前复核。

use super::gateway::PolicyGateway;
use crate::policy::risk::RiskInput;
use crate::policy::rule::ExclusionRules;
use crate::types::cleanup::{CleanupKind, CleanupOrigin, RiskLevel};

#[test]
fn classify_locks_protected_path_and_marks_rule() {
    let gw = PolicyGateway::standard();
    let input = RiskInput::new(
        CleanupKind::File,
        CleanupOrigin::Traced,
        r"c:\windows\system32\kernel32.dll",
    );
    let v = gw.classify(&input);
    assert_eq!(v.risk, RiskLevel::Critical);
    assert!(v.locked);
    assert_eq!(v.rule_id, "risk.protected-hit");
}

#[test]
fn classify_marks_user_exclusion_and_protected_publisher_paths() {
    let gw = PolicyGateway::new(
        crate::policy::ProtectedRules::standard(),
        ExclusionRules::new(&["D:\\Keep".to_string()], &[], &[]),
    );
    let mut input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"d:\keep\a.dll");
    input.protected_hit = false;
    let v = gw.classify(&input);
    assert!(v.locked);
    assert!(gw.is_protected(CleanupKind::File, r"d:\keep\a.dll"));
}

#[test]
fn precheck_rejects_locked_and_lexically_invalid_targets() {
    let gw = PolicyGateway::standard();
    let mut input = RiskInput::new(
        CleanupKind::File,
        CleanupOrigin::Traced,
        r"c:\windows\win.ini",
    );
    input.in_target_install_path = false;
    let verdict = gw.classify(&input);
    assert!(gw
        .precheck(CleanupKind::File, r"c:\windows\win.ini", &verdict)
        .is_err());

    let safe_input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"d:\app\a.dll");
    let safe_verdict = gw.classify(&safe_input);
    assert!(gw
        .precheck(CleanupKind::File, r"d:\app\a.dll", &safe_verdict)
        .is_ok());
    let err = gw.precheck(
        CleanupKind::File,
        r"d:\app\..\..\windows\win.ini",
        &safe_verdict,
    );
    assert!(err.is_err());
    if let Err(e) = err {
        assert_eq!(e.code().stable, "policy.path_traversal");
    }
}

#[test]
fn user_exclusion_matches_registry_pattern() {
    let gw = PolicyGateway::new(
        crate::policy::ProtectedRules::standard(),
        ExclusionRules::new(&[], &[], &["HKCU\\Software\\Shared*".to_string()]),
    );
    assert!(gw.is_protected(CleanupKind::RegistryKey, r"HKCU\Software\SharedThing\Key"));
    assert!(!gw.is_protected(CleanupKind::RegistryKey, r"HKCU\Software\Acme\Key"));
}
