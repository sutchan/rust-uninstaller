// crates/uninstaller-platform/src/registry/uninstall_keys.rs v0.1.0
//! 卸载键三视图枚举（docs/ARCHITECTURE.md §6.1、PRD FR-01 规则 2、AC-01-2/4）。
//!
//! 使用 `winreg` 显式指定 `KEY_WOW64_64KEY` / `KEY_WOW64_32KEY`，避免 WOW64 重定向混淆；
//! 单个损坏键或不可读字段只记 Warn + 降级标记，绝不中断扫描。

use uninstaller_core::errors::codes::{SCAN_SOURCE_ACCESS_DENIED, SCAN_SOURCE_DEGRADED};
use uninstaller_core::types::app::AppArch;
use uninstaller_core::types::group::AppSourceKind;
use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
};
use winreg::RegKey;

use crate::registry::read::build_record;
use crate::registry::{RegistryDegradation, RegistryOutcome};
use crate::win::io_error_tag;

/// 标准卸载键相对路径（不含 hive 前缀）。
const UNINSTALL_REL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
/// 32 位视图相对路径（显式 WOW6432Node）。
const UNINSTALL_WOW64_REL: &str =
    r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";

/// 三个卸载键视图。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryView {
    /// HKLM 64 位视图。
    Hklm64,
    /// HKLM Wow6432Node（32 位视图）。
    Hklm32,
    /// HKCU 当前用户视图。
    Hkcu,
}

impl RegistryView {
    /// 全部视图（固定顺序：64 位 → 32 位 → HKCU）。
    pub const ALL: [Self; 3] = [Self::Hklm64, Self::Hklm32, Self::Hkcu];

    /// 打开该视图所需的 `KEY_WOW64_*` 标志。
    #[must_use]
    pub const fn flags(self) -> u32 {
        match self {
            Self::Hklm64 | Self::Hkcu => KEY_READ | KEY_WOW64_64KEY,
            Self::Hklm32 => KEY_READ | KEY_WOW64_32KEY,
        }
    }

    /// 该视图的相对注册表路径。
    #[must_use]
    pub const fn relative_path(self) -> &'static str {
        match self {
            Self::Hklm64 | Self::Hkcu => UNINSTALL_REL,
            Self::Hklm32 => UNINSTALL_WOW64_REL,
        }
    }

    /// 来源键前缀（用于构造完整的 `source_key` 标签）。
    #[must_use]
    pub const fn key_prefix(self) -> &'static str {
        match self {
            Self::Hklm64 => r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            Self::Hklm32 => r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            Self::Hkcu => r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        }
    }

    /// 来源类型标签。
    #[must_use]
    pub const fn source_kind(self) -> AppSourceKind {
        match self {
            Self::Hklm64 | Self::Hkcu => AppSourceKind::RegistryUninstall64,
            Self::Hklm32 => AppSourceKind::RegistryUninstall32,
        }
    }

    /// 视图推断架构。
    #[must_use]
    pub const fn architecture(self) -> AppArch {
        match self {
            Self::Hklm64 => AppArch::X64,
            Self::Hklm32 => AppArch::X86,
            Self::Hkcu => AppArch::Neutral,
        }
    }
}

/// 枚举三视图卸载键；任何单视图失败只记降级并继续其余视图。
#[must_use]
pub fn scan_uninstall_views() -> RegistryOutcome {
    let mut outcome = RegistryOutcome::default();
    for view in RegistryView::ALL {
        let hive = match view {
            RegistryView::Hkcu => HKEY_CURRENT_USER,
            RegistryView::Hklm64 | RegistryView::Hklm32 => HKEY_LOCAL_MACHINE,
        };
        let base = RegKey::predef(hive);
        let root = base.open_subkey_with_flags(view.relative_path(), view.flags());
        let root = match root {
            Ok(k) => k,
            Err(err) => {
                outcome.degradations.push(RegistryDegradation {
                    target: view.key_prefix().to_string(),
                    code: SCAN_SOURCE_ACCESS_DENIED.stable,
                    message: format!("卸载键视图不可读: {}", io_error_tag(&err)),
                });
                continue;
            }
        };
        scan_view(&root, view, &mut outcome);
    }
    outcome
}

/// 枚举单个视图下的全部卸载子键。
fn scan_view(root: &RegKey, view: RegistryView, outcome: &mut RegistryOutcome) {
    for entry in root.enum_keys() {
        let name = match entry {
            Ok(n) => n,
            Err(err) => {
                outcome.degradations.push(RegistryDegradation {
                    target: view.key_prefix().to_string(),
                    code: SCAN_SOURCE_DEGRADED.stable,
                    message: format!("子键枚举中断: {}", io_error_tag(&err)),
                });
                continue;
            }
        };
        let sub = root.open_subkey_with_flags(&name, KEY_READ | view.flags());
        let sub = match sub {
            Ok(k) => k,
            Err(err) => {
                outcome.degradations.push(RegistryDegradation {
                    target: crate::win::join_reg_path(view.key_prefix(), &name),
                    code: SCAN_SOURCE_ACCESS_DENIED.stable,
                    message: format!("损坏或受限卸载键: {}", io_error_tag(&err)),
                });
                continue;
            }
        };
        let source_key = crate::win::join_reg_path(view.key_prefix(), &name);
        let (rec, mut degr) =
            build_record(&sub, &source_key, view.source_kind(), view.architecture());
        if !rec.display_name.trim().is_empty() {
            outcome.records.push(rec);
        }
        outcome.degradations.append(&mut degr);
    }
}
