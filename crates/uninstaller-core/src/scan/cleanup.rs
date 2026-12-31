// crates/uninstaller-core/src/scan/cleanup.rs v0.1.0
//! 扫描/记录解析阶段的 `CleanupItem` 构造与 D7 `partial_path` 落位。
//!
//! D7（架构师裁定 2026-12-31）：`resolved == false` 的 `partial_path` 追踪记录
//! 必须生成 `risk >= caution` 且 `selected == false` 的 `CleanupItem`，允许人工勾选
//! 并走等级 2/3 确认；其不计入 `totals.selected`（对应待 QA 登记的 TC）。

use crate::policy::risk::{classify, RiskInput, RiskVerdict};
use crate::search::normalize::normalize_path_for_compare;
use crate::types::app::InstalledApp;
use crate::types::cleanup::{CleanupItem, CleanupKind, CleanupOrigin, OpResult, RiskLevel};
use crate::types::trace::TraceRecord;
use crate::types::trace_enums::{TraceOp, TraceTarget};

/// `CleanupItem` 构造所需的策略上下文（纯判定，无 I/O）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RiskContext {
    /// 命中受保护路径/注册表分支。
    pub protected_hit: bool,
    /// 命中用户排除列表。
    pub user_exclusion_hit: bool,
    /// 位于共享目录。
    pub shared_location: bool,
    /// 名称/发布者为模糊命中。
    pub fuzzy_match: bool,
    /// 位于目标安装目录子树内。
    pub in_target_install_path: bool,
    /// 与目标应用精确匹配。
    pub exact_identity: bool,
}

/// 勾选汇总（D7 判据：`partial_path` 项不计入 `selected`）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectionTotals {
    /// 清理项总数。
    pub total: usize,
    /// 默认勾选数。
    pub selected: usize,
}

/// 统计清理项总数与默认勾选数。
#[must_use]
pub fn selection_totals(items: &[CleanupItem]) -> SelectionTotals {
    SelectionTotals {
        total: items.len(),
        selected: items.iter().filter(|item| item.selected).count(),
    }
}

/// D7：`resolved=false` 时把风险抬升至至少 `caution`；系统级/受保护级保持原判。
#[must_use]
pub fn escalate_partial_path(verdict: RiskVerdict) -> RiskVerdict {
    if verdict.risk < RiskLevel::Caution {
        RiskVerdict {
            risk: RiskLevel::Caution,
            locked: verdict.locked,
            rule_id: "risk.partial-path",
        }
    } else {
        verdict
    }
}

/// 由一条追踪记录构造 `CleanupItem`（D7 落点）。
#[must_use]
pub fn cleanup_item_from_trace(
    rec: &TraceRecord,
    owner: &InstalledApp,
    ctx: &RiskContext,
) -> CleanupItem {
    let kind = cleanup_kind(rec.target);
    let target = normalize_path_for_compare(&rec.path);
    let operation_allowed = matches!(rec.op, TraceOp::Create | TraceOp::Write | TraceOp::Rename);
    let input = RiskInput {
        kind,
        origin: CleanupOrigin::Traced,
        target: &target,
        resolved: rec.resolved,
        operation_allowed,
        protected_hit: ctx.protected_hit,
        user_exclusion_hit: ctx.user_exclusion_hit,
        shared_location: ctx.shared_location,
        fuzzy_match: ctx.fuzzy_match,
        in_target_install_path: ctx.in_target_install_path,
        exact_identity: ctx.exact_identity,
    };
    let mut verdict = classify(&input);
    if !rec.resolved {
        verdict = escalate_partial_path(verdict);
    }
    CleanupItem {
        id: format!("cleanup-{}", rec.record_id),
        kind,
        path_or_key: rec.path.clone(),
        value_name: rec.value_name.clone(),
        origin: CleanupOrigin::Traced,
        rule_id: verdict.rule_id.to_string(),
        reason: if rec.resolved {
            "cleanup.reason.traced".to_string()
        } else {
            "cleanup.reason.partial_path".to_string()
        },
        reason_args: Vec::new(),
        risk: verdict.risk,
        locked: verdict.locked,
        selected: verdict.default_selected(),
        owner_app_id: owner.id.clone(),
        owner_app_name: owner.display_name.clone(),
        trace_session_id: Some(rec.session_id.clone()),
        size_bytes: None,
        exists_at_scan: false,
        backup_ref: None,
        error_code: None,
        error_kind: None,
        result: OpResult::Pending,
        service_original_state: None,
        duplicate_of: None,
    }
}

/// 批量构造清理项（保持记录顺序）。
#[must_use]
pub fn cleanup_items_from_traces(
    records: &[TraceRecord],
    owner: &InstalledApp,
    ctx: &RiskContext,
) -> Vec<CleanupItem> {
    records
        .iter()
        .map(|rec| cleanup_item_from_trace(rec, owner, ctx))
        .collect()
}

/// 追踪目标类型 → 清理项种类。
#[must_use]
pub fn cleanup_kind(target: TraceTarget) -> CleanupKind {
    match target {
        TraceTarget::File => CleanupKind::File,
        TraceTarget::Directory => CleanupKind::Directory,
        TraceTarget::RegistryKey => CleanupKind::RegistryKey,
        TraceTarget::RegistryValue => CleanupKind::RegistryValue,
    }
}
