// crates/uninstaller-core/src/scan/group.rs v0.1.0
//! 四类分组判定（docs/DATA-MODEL.md §3.2；PRD FR-01 规则 1）。
//!
//! 优先级：Store → Hidden → System(update/parent) → System(Microsoft 系统组件) → Apps。
//! 合并后的结论决定分组，不因单条来源分歧产生两行（§3.1 第 7 条）。

use crate::provider::records::RawAppRecord;
use crate::search::normalize::normalize_name;
use crate::types::app::InstalledApp;
use crate::types::group::AppGroup;

use super::GroupCounts;

/// 分组判定输入（允许携带 `RawAppRecord` 未覆盖的 `ParentKeyName`/`ReleaseType`）。
#[derive(Clone, Copy, Debug)]
pub struct GroupInput<'a> {
    /// 是否 Appx/MSIX 包。
    pub is_appx: bool,
    /// `SystemComponent=1`。
    pub system_component: bool,
    /// `NoRemove=1`。
    pub no_remove: bool,
    /// `NoModify=1`。
    pub no_modify: bool,
    /// 是否存在卸载命令。
    pub has_uninstall_command: bool,
    /// 显示名原文。
    pub display_name: &'a str,
    /// 发布者原文。
    pub publisher: &'a str,
    /// `ParentKeyName` 原文（系统更新子键常见）。
    pub parent_key_name: &'a str,
    /// `ReleaseType` 原文（Update / Hotfix / Service Pack 等）。
    pub release_type: &'a str,
}

impl<'a> GroupInput<'a> {
    /// 由原始记录构造（无 `ParentKeyName`/`ReleaseType` 时为空串）。
    #[must_use]
    pub fn from_record(rec: &'a RawAppRecord) -> Self {
        Self {
            is_appx: rec.is_appx,
            system_component: rec.system_component,
            no_remove: rec.no_remove,
            no_modify: rec.no_modify,
            has_uninstall_command: !rec.uninstall_command.trim().is_empty(),
            display_name: &rec.display_name,
            publisher: &rec.publisher,
            parent_key_name: "",
            release_type: "",
        }
    }
}

/// 按 §3.2 优先级判定分组。
#[must_use]
pub fn classify_group(input: &GroupInput<'_>) -> AppGroup {
    // 规则 1：Appx/MSIX 包 → Store
    if input.is_appx {
        return AppGroup::Store;
    }
    // 规则 2：SystemComponent 且无卸载通道或禁止修改/卸载 → Hidden
    if input.system_component
        && (!input.has_uninstall_command || input.no_remove || input.no_modify)
    {
        return AppGroup::Hidden;
    }
    // 规则 3：更新子键或 ReleaseType 命中 → System
    if !input.parent_key_name.trim().is_empty() || is_update_release_type(input.release_type) {
        return AppGroup::System;
    }
    // 规则 4：Microsoft 系统组件（名称/系统组件标记双重满足）
    if is_microsoft_publisher(input.publisher)
        && (input.system_component || is_system_component_name(input.display_name))
    {
        return AppGroup::System;
    }
    // 规则 5：其余 → Apps
    AppGroup::Apps
}

/// 统计四类分组条目数（供 AC-01-2 断言）。
#[must_use]
pub fn group_counts(apps: &[InstalledApp]) -> GroupCounts {
    let mut counts = GroupCounts::default();
    for app in apps {
        match app.group {
            AppGroup::Apps => counts.apps += 1,
            AppGroup::System => counts.system += 1,
            AppGroup::Hidden => counts.hidden += 1,
            AppGroup::Store => counts.store += 1,
        }
    }
    counts
}

/// `ReleaseType` 是否含 Update / Hotfix / Security Update / Service Pack。
fn is_update_release_type(release_type: &str) -> bool {
    let norm = normalize_name(release_type);
    ["update", "hotfix", "security update", "service pack"]
        .iter()
        .any(|token| norm.contains(token))
}

/// 归一化发布者是否属于 Microsoft 系统组件发布者集合。
fn is_microsoft_publisher(publisher: &str) -> bool {
    let norm = normalize_name(publisher);
    matches!(
        norm.as_str(),
        "microsoft corporation"
            | "microsoft windows"
            | "microsoft® windows®"
            | "microsoft® corporation"
            | "microsoft"
    )
}

/// 名称是否属于 Microsoft 系统组件清单（保守启发式，避免把普通桌面软件误归 System）。
fn is_system_component_name(display_name: &str) -> bool {
    let norm = normalize_name(display_name);
    norm.starts_with("microsoft windows")
        || [
            "update for",
            "hotfix for",
            "security update for",
            "windows defender",
        ]
        .iter()
        .any(|prefix| norm.starts_with(prefix))
}
