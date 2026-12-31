// crates/uninstaller-core/src/policy/risk.rs v0.1.0
//! 风险分级判定表（`docs/DATA-MODEL.md` §3.3、`docs/ARCHITECTURE.md` §8.1）。
//!
//! 六条规则按顺序判定，**首个命中即终止**；纯函数、无 I/O，可在任意平台单测。
//! 默认勾选式（DATA-MODEL §3.4）：`selected = (risk == safe) && !locked && …`，
//! 由 [`default_selected`] 提供。

use crate::types::cleanup::{CleanupKind, CleanupOrigin, RiskLevel};

use super::rule::rule_id;

/// 风险判定输入（来自 `CleanupItem` + 策略上下文）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RiskInput<'a> {
    /// 清理项种类。
    pub kind: CleanupKind,
    /// 来源（追踪或启发式）。
    pub origin: CleanupOrigin,
    /// 规范化后的目标比较键（路径：小写 `\` 分隔；注册表键：小写 `\` 分隔；
    /// `ComObject` 为 DLL 路径；`ScheduledTask` 为任务路径）。
    pub target: &'a str,
    /// 追踪记录路径是否完全还原（启发式项恒为 `true`）。
    pub resolved: bool,
    /// 追踪记录的操作类型是否属于 `Create`/`Write`/`Rename`（启发式项恒为 `true`）。
    pub operation_allowed: bool,
    /// 命中受保护路径/注册表分支/受保护进程。
    pub protected_hit: bool,
    /// 命中用户排除列表。
    pub user_exclusion_hit: bool,
    /// 位于共享目录（`Program Files\Common Files`、`ProgramData` 根第一层、`Windows\Temp` 根）。
    pub shared_location: bool,
    /// 名称/发布者为模糊（子序列）命中。
    pub fuzzy_match: bool,
    /// 位于目标 `install_location` 子树内。
    pub in_target_install_path: bool,
    /// 名称/发布者与目标应用精确匹配。
    pub exact_identity: bool,
}

impl<'a> RiskInput<'a> {
    /// 以最小上下文构造输入：启发式来源、已还原、非共享、非模糊、非安装目录内。
    #[must_use]
    pub fn new(kind: CleanupKind, origin: CleanupOrigin, target: &'a str) -> Self {
        Self {
            kind,
            origin,
            target,
            resolved: true,
            operation_allowed: true,
            protected_hit: false,
            user_exclusion_hit: false,
            shared_location: false,
            fuzzy_match: false,
            in_target_install_path: false,
            exact_identity: false,
        }
    }
}

/// 风险判定结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RiskVerdict {
    /// 风险级别。
    pub risk: RiskLevel,
    /// 禁止级标记：命中保护表/用户排除列表时不可勾选、不可执行。
    pub locked: bool,
    /// 命中的规则 ID（`risk.*`，写入 `CleanupItem.rule_id` 便于日志追溯）。
    pub rule_id: &'static str,
}

impl RiskVerdict {
    /// 默认是否勾选：`(risk == safe) && !locked`（DATA-MODEL §3.4 的简化式）。
    #[must_use]
    pub fn default_selected(&self) -> bool {
        default_selected(self.risk, self.locked)
    }

    /// 是否走等级 3 确认（输入应用名）：仅 `critical && !locked`（B-05 已闭环）。
    #[must_use]
    pub fn requires_name_confirmation(&self) -> bool {
        self.risk == RiskLevel::Critical && !self.locked
    }
}

/// 默认勾选式：`selected = (risk == safe) && !locked && !matched_protected_publisher
/// && !matched_user_exclusion`（DATA-MODEL §3.4）。受保护发布者与用户排除项均已通过
/// `locked` 置位，故简化式为 `safe && !locked`。
#[must_use]
pub fn default_selected(risk: RiskLevel, locked: bool) -> bool {
    risk == RiskLevel::Safe && !locked
}

/// 判定规则 2 的系统级目标（服务/驱动、系统路径计划任务、System32/SysWOW64 下 COM、
/// `UserChoice` 键）。
#[must_use]
pub fn is_system_tier(kind: CleanupKind, target: &str) -> bool {
    match kind {
        CleanupKind::Service | CleanupKind::Driver => true,
        // 任务计划路径为 `\Microsoft\Windows\...`（比较键已小写）
        CleanupKind::ScheduledTask => target.starts_with("\\microsoft\\windows"),
        // COM：InprocServer32 指向 System32 / SysWOW64
        CleanupKind::ComObject => {
            target.contains("\\windows\\system32\\") || target.contains("\\windows\\syswow64\\")
        }
        CleanupKind::RegistryKey | CleanupKind::RegistryValue => is_user_choice_key(target),
        CleanupKind::FileAssociation => target.contains("userchoice"),
        _ => false,
    }
}

/// 是否为 `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\<.ext>\UserChoice`。
fn is_user_choice_key(target: &str) -> bool {
    target.starts_with("hkcu\\software\\microsoft\\windows\\currentversion\\explorer\\fileexts\\")
        && target.ends_with("\\userchoice")
}

/// 按 DATA-MODEL §3.3 六条规则判定风险与锁定状态（首个命中即终止）。
#[must_use]
pub fn classify(input: &RiskInput<'_>) -> RiskVerdict {
    // 规则 1：命中受保护路径/注册表分支/用户排除列表 → critical + locked
    if input.protected_hit || input.user_exclusion_hit {
        return RiskVerdict { risk: RiskLevel::Critical, locked: true, rule_id: rule_id::RISK_PROTECTED_HIT };
    }
    // 规则 2：系统级目标 → critical（非 locked，走等级 3 确认）
    if is_system_tier(input.kind, input.target) {
        return RiskVerdict { risk: RiskLevel::Critical, locked: false, rule_id: rule_id::RISK_SYSTEM_TIER };
    }
    // 规则 3：共享目录或模糊命中 → caution
    if input.shared_location || input.fuzzy_match {
        return RiskVerdict { risk: RiskLevel::Caution, locked: false, rule_id: rule_id::RISK_SHARED_OR_FUZZY };
    }
    // 规则 4：追踪记录精确命中（已还原且操作类型属于 Create/Write/Rename）→ safe
    if input.origin == CleanupOrigin::Traced && input.resolved && input.operation_allowed {
        return RiskVerdict { risk: RiskLevel::Safe, locked: false, rule_id: rule_id::RISK_TRACED_EXACT };
    }
    // 规则 5：位于目标安装目录子树内且名称/发布者精确匹配 → safe
    if input.in_target_install_path && input.exact_identity {
        return RiskVerdict { risk: RiskLevel::Safe, locked: false, rule_id: rule_id::RISK_INSTALL_PATH_EXACT };
    }
    // 规则 6：其余启发式命中 → caution
    RiskVerdict { risk: RiskLevel::Caution, locked: false, rule_id: rule_id::RISK_HEURISTIC_OTHER }
}

#[cfg(test)]
mod tests {
    use super::{RiskInput, RiskVerdict, classify, default_selected, is_system_tier};
    use crate::types::cleanup::{CleanupKind, CleanupOrigin, RiskLevel};

    #[test]
    fn protected_hit_is_critical_and_locked() {
        let mut input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"c:\windows\system32\x.dll");
        input.protected_hit = true;
        let v = classify(&input);
        assert_eq!(v.risk, RiskLevel::Critical);
        assert!(v.locked);
        assert_eq!(v.rule_id, "risk.protected-hit");
        assert!(!v.default_selected());
        assert!(!v.requires_name_confirmation());
    }

    #[test]
    fn user_exclusion_locks_otherwise_safe_item() {
        let mut input = RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"d:\app\a.dll");
        input.user_exclusion_hit = true;
        let v = classify(&input);
        assert_eq!(v.rule_id, "risk.protected-hit");
        assert!(v.locked);
    }

    #[test]
    fn service_and_driver_are_system_tier_critical_not_locked() {
        let v = classify(&RiskInput::new(CleanupKind::Service, CleanupOrigin::Heuristic, "acmesvc"));
        assert_eq!(v.risk, RiskLevel::Critical);
        assert!(!v.locked);
        assert_eq!(v.rule_id, "risk.system-tier");
        assert!(v.requires_name_confirmation());
        assert!(is_system_tier(CleanupKind::ScheduledTask, r"\microsoft\windows\foo"));
        assert!(!is_system_tier(CleanupKind::ScheduledTask, r"\acme\update"));
    }

    #[test]
    fn system_com_and_user_choice_are_system_tier() {
        assert!(is_system_tier(CleanupKind::ComObject, r"c:\windows\system32\shell32.dll"));
        assert!(is_system_tier(
            CleanupKind::RegistryKey,
            r"hkcu\software\microsoft\windows\currentversion\explorer\fileexts\.txt\userchoice"
        ));
        assert!(!is_system_tier(CleanupKind::RegistryKey, r"hkcu\software\acme\app"));
    }

    #[test]
    fn shared_or_fuzzy_is_caution() {
        let mut input = RiskInput::new(CleanupKind::File, CleanupOrigin::Heuristic, r"c:\programdata\x.dat");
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
        let v = classify(&RiskInput::new(CleanupKind::File, CleanupOrigin::Traced, r"d:\app\a.dll"));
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
        let mut input = RiskInput::new(CleanupKind::RegistryKey, CleanupOrigin::Heuristic, r"hkcu\software\acme");
        input.in_target_install_path = true;
        input.exact_identity = true;
        assert_eq!(classify(&input).rule_id, "risk.install-path-exact");
        input.exact_identity = false;
        assert_eq!(classify(&input).rule_id, "risk.heuristic-other");
    }

    #[test]
    fn heuristic_other_is_caution_not_selected_by_default() {
        let v = classify(&RiskInput::new(CleanupKind::Shortcut, CleanupOrigin::Heuristic, r"c:\users\a\desktop\x.lnk"));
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
        let locked_safe = RiskVerdict { risk: RiskLevel::Safe, locked: true, rule_id: "risk.protected-hit" };
        assert!(!locked_safe.default_selected());
    }
}
