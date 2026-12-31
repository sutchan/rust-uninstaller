// crates/uninstaller-core/src/policy/gateway.rs v0.1.0
//! `PolicyGateway`：唯一策略校验入口（docs/ARCHITECTURE.md §8、docs/API-REFERENCE.md §4）。
//!
//! **纯判定、无 I/O 副作用**；`precheck` 在每次写前重新执行（队列条目亦不豁免）。

use crate::errors::{CoreError, ErrorCode};
use crate::types::cleanup::{CleanupKind, RiskLevel};

use super::protected::ProtectedRules;
use super::risk::{RiskInput, RiskVerdict, classify};
use super::rule::ExclusionRules;
use super::safe::{SafePath, SafeRegKey};

/// 策略网关：风险分级 + 内置保护表 + 用户排除列表 + 执行前复核。
#[derive(Clone, Debug)]
pub struct PolicyGateway {
    protected: ProtectedRules,
    exclusions: ExclusionRules,
}

impl PolicyGateway {
    /// 由已探测的系统根目录保护表与用户排除列表装配。
    #[must_use]
    pub fn new(protected: ProtectedRules, exclusions: ExclusionRules) -> Self {
        Self { protected, exclusions }
    }

    /// 标准根目录（`C:\Windows` 等）+ 空排除列表，供测试与降级装配使用。
    #[must_use]
    pub fn standard() -> Self {
        Self::new(ProtectedRules::standard(), ExclusionRules::default())
    }

    /// 内置保护表。
    #[must_use]
    pub fn protected(&self) -> &ProtectedRules {
        &self.protected
    }

    /// 用户排除列表。
    #[must_use]
    pub fn exclusions(&self) -> &ExclusionRules {
        &self.exclusions
    }

    /// 目标是否命中受保护表（按种类分派路径/注册表判定）。
    #[must_use]
    pub fn hits_protected(&self, kind: CleanupKind, target: &str) -> bool {
        match kind {
            CleanupKind::File | CleanupKind::Directory | CleanupKind::Shortcut => {
                self.protected.is_protected_path(target)
            }
            CleanupKind::RegistryKey | CleanupKind::RegistryValue => self.protected.is_protected_registry(target),
            CleanupKind::Service | CleanupKind::Driver => self.protected.is_protected_service(target),
            // COM 对象/关联/任务计划按路径或键判定，由上层上下文提供
            CleanupKind::ComObject | CleanupKind::FileAssociation | CleanupKind::ScheduledTask => false,
        }
    }

    /// 目标是否命中用户排除列表（不可词法规范化的目标视为命中，保守拒绝）。
    #[must_use]
    pub fn hits_user_exclusion(&self, kind: CleanupKind, target: &str) -> bool {
        if self.exclusions.is_empty() {
            return false;
        }
        match kind {
            CleanupKind::File | CleanupKind::Directory | CleanupKind::Shortcut => {
                SafePath::new(target).map_or(true, |p| self.exclusions.matches_path(&p))
            }
            CleanupKind::RegistryKey | CleanupKind::RegistryValue => {
                SafeRegKey::new(target).map_or(true, |k| self.exclusions.matches_registry(&k))
            }
            _ => false,
        }
    }

    /// 统一保护查询：内置保护表或用户排除列表命中（`is_protected(path_or_key)`）。
    #[must_use]
    pub fn is_protected(&self, kind: CleanupKind, target: &str) -> bool {
        self.hits_protected(kind, target) || self.hits_user_exclusion(kind, target)
    }

    /// 风险分级入口：补齐保护命中上下文后按 DATA-MODEL §3.3 判定。
    #[must_use]
    pub fn classify(&self, input: &RiskInput<'_>) -> RiskVerdict {
        let mut effective = *input;
        effective.protected_hit =
            input.protected_hit || self.hits_protected(input.kind, input.target);
        effective.user_exclusion_hit =
            input.user_exclusion_hit || self.hits_user_exclusion(input.kind, input.target);
        classify(&effective)
    }

    /// 执行前复核（每次写前重新调用，队列条目亦不豁免）。
    ///
    /// 拒绝条件：判定为 `locked`（禁止级）→ `policy.protected_hit`；目标无法通过
    /// `SafePath`/`SafeRegKey` 纯词法校验 → 对应 `policy.*` 错误码（含穿越防护）。
    pub fn precheck(&self, kind: CleanupKind, target: &str, verdict: &RiskVerdict) -> Result<(), CoreError> {
        if verdict.locked {
            return Err(CoreError::new(
                ErrorCode::POLICY_PROTECTED_HIT,
                "policy_precheck",
                target,
                "hint.check_path",
                "目标为禁止级（受保护或用户排除），不可执行",
            ));
        }
        // 词法层复核：构造即校验（E-11），任何不合规目标在此被拒绝
        match kind {
            CleanupKind::File | CleanupKind::Directory | CleanupKind::Shortcut => {
                SafePath::new(target).map(|_| ())
            }
            CleanupKind::RegistryKey | CleanupKind::RegistryValue => SafeRegKey::new(target).map(|_| ()),
            _ => Ok(()),
        }
    }

    /// 便捷判定：目标是否必须进入等级 3 确认（输入应用名）。
    #[must_use]
    pub fn requires_name_confirmation(&self, verdict: &RiskVerdict) -> bool {
        verdict.risk == RiskLevel::Critical && !verdict.locked
    }
}

#[cfg(test)]
mod tests {
    use super::PolicyGateway;
    use crate::policy::risk::RiskInput;
    use crate::policy::rule::ExclusionRules;
    use crate::types::cleanup::{CleanupKind, CleanupOrigin, RiskLevel};

    #[test]
    fn classify_locks_protected_path_and_marks_rule() {
        let gw = PolicyGateway::standard();
        let input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"c:\windows\system32\kernel32.dll");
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
        let mut input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"c:\windows\win.ini");
        input.in_target_install_path = false;
        let verdict = gw.classify(&input);
        assert!(gw.precheck(CleanupKind::File, r"c:\windows\win.ini", &verdict).is_err());

        let safe_input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"d:\app\a.dll");
        let safe_verdict = gw.classify(&safe_input);
        assert!(gw.precheck(CleanupKind::File, r"d:\app\a.dll", &safe_verdict).is_ok());
        let err = gw.precheck(CleanupKind::File, r"d:\app\..\..\windows\win.ini", &safe_verdict);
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
}
