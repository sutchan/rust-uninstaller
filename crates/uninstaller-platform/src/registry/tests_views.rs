// crates/uninstaller-platform/src/registry/tests_views.rs v0.1.0
//! 卸载键三视图标签的纯逻辑单测（WOW64 标志、相对路径、来源前缀与来源类型）。
//!
//! 只校验常量映射，不访问注册表，也不依赖 Windows SDK。

use uninstaller_core::types::app::AppArch;
use uninstaller_core::types::group::AppSourceKind;
use winreg::enums::{KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY};

use super::uninstall_keys::RegistryView;

#[test]
fn registry_views_expose_distinct_wow64_flags_paths_and_kinds() {
    assert_eq!(RegistryView::Hklm64.flags(), KEY_READ | KEY_WOW64_64KEY);
    assert_eq!(RegistryView::Hkcu.flags(), KEY_READ | KEY_WOW64_64KEY);
    assert_eq!(RegistryView::Hklm32.flags(), KEY_READ | KEY_WOW64_32KEY);
    assert_ne!(
        RegistryView::Hklm64.flags(),
        RegistryView::Hklm32.flags(),
        "32 位视图必须使用 KEY_WOW64_32KEY 以避开 WOW64 重定向"
    );
    assert_eq!(
        RegistryView::Hklm32.relative_path(),
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"
    );
    assert_eq!(
        RegistryView::Hklm64.relative_path(),
        RegistryView::Hkcu.relative_path(),
        "64 位视图与 HKCU 使用同一相对路径"
    );
    assert!(RegistryView::Hklm64.key_prefix().starts_with("HKLM"));
    assert!(RegistryView::Hklm32
        .key_prefix()
        .starts_with(r"HKLM\SOFTWARE\WOW6432Node"));
    assert!(RegistryView::Hkcu.key_prefix().starts_with("HKCU"));
    for view in RegistryView::ALL {
        assert!(view
            .key_prefix()
            .ends_with(r"Microsoft\Windows\CurrentVersion\Uninstall"));
    }
    assert_eq!(
        RegistryView::Hklm32.source_kind(),
        AppSourceKind::RegistryUninstall32
    );
    assert_eq!(
        RegistryView::Hklm64.source_kind(),
        AppSourceKind::RegistryUninstall64
    );
    assert_eq!(
        RegistryView::Hkcu.source_kind(),
        AppSourceKind::RegistryUninstall64
    );
    assert_eq!(RegistryView::Hklm64.architecture(), AppArch::X64);
    assert_eq!(RegistryView::Hklm32.architecture(), AppArch::X86);
    assert_eq!(RegistryView::Hkcu.architecture(), AppArch::Neutral);
    assert_eq!(RegistryView::ALL.len(), 3);
}
