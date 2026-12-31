// crates/uninstaller-core/src/provider/contract_tests.rs v0.1.0
//! L2 平台契约断言（docs/QA-PLAN.md §2.1、§6.1；T09）。
//!
//! 同一套断言在 core 用 `FakePlatformProvider` 跑通，在 platform 用 `WindowsProvider`
//! 跑通，保证两者的输出不变量一致：来源标签合法、降级语义真实、字段不含控制字符、
//! 图标缓存目录与像素数据合法。本模块仅在测试或 `test-support` feature 下编译。

#[cfg(test)]
#[path = "tests_contract.rs"]
mod tests_contract;

use crate::provider::records::{IconData, IconSpec};
use crate::provider::{AppSourceProvider, IconProvider, PlatformProvider};
use crate::types::group::{AppGroup, AppSourceKind};

/// 断言 `AppSourceProvider` 的三数据源契约。
///
/// `expect_registry` 为 `true` 时要求注册表视图至少返回 1 条记录（用于真实 Windows
/// 与预置夹具；空夹具场景传 `false`）。
pub fn assert_app_source_contract(provider: &dyn AppSourceProvider, expect_registry: bool) {
    let registry = provider.scan_registry_views();
    if expect_registry {
        assert!(!registry.is_empty(), "注册表三视图应至少返回 1 条记录");
    }
    for rec in &registry {
        let source = rec.source.as_ref().expect("注册表记录必须标注来源标签");
        assert!(
            matches!(
                source.kind,
                AppSourceKind::RegistryUninstall64 | AppSourceKind::RegistryUninstall32
            ),
            "注册表来源标签应为 64/32 位视图: {:?}",
            source.kind
        );
        assert!(
            source.source_key.contains("Uninstall"),
            "来源键应指向 Uninstall 子键: {}",
            source.source_key
        );
        assert!(
            source.source_key.starts_with("HKLM\\") || source.source_key.starts_with("HKCU\\"),
            "注册表来源键应以 HKLM/HKCU 开头: {}",
            source.source_key
        );
        assert!(
            !normalize_name(&rec.display_name).is_empty(),
            "显示名不得为空"
        );
        assert_no_control_chars(&rec.display_name, "DisplayName");
        assert_no_control_chars(&rec.publisher, "Publisher");
        assert_no_control_chars(&rec.install_location, "InstallLocation");
        if source.kind == AppSourceKind::RegistryUninstall32 {
            assert!(
                source.source_key.contains("WOW6432Node")
                    || source.source_key.contains("Wow6432Node"),
                "32 位视图来源键应体现 Wow6432Node: {}",
                source.source_key
            );
        }
    }

    let msi = provider.scan_msi_products();
    for rec in &msi {
        let source = rec.source.as_ref().expect("MSI 记录必须标注来源标签");
        assert!(
            matches!(
                source.kind,
                AppSourceKind::MsiProduct | AppSourceKind::MsiInstallProperties
            ),
            "MSI 来源标签不合法: {:?}",
            source.kind
        );
        assert!(
            !rec.product_code.trim().is_empty(),
            "MSI 记录须有 ProductCode"
        );
        assert!(
            !normalize_name(&rec.display_name).is_empty(),
            "MSI 显示名不得为空"
        );
    }

    let store = provider.scan_store_packages();
    if store.unsupported || store.degraded.is_some() {
        assert!(
            store.records.is_empty(),
            "Store 降级/不支持时不得返回假空列表以外的记录"
        );
        if let Some(reason) = store.degraded.as_deref() {
            assert!(!reason.trim().is_empty(), "降级原因不得为空串");
        }
    }
    for rec in &store.records {
        let source = rec.source.as_ref().expect("Store 记录必须标注来源标签");
        assert_eq!(source.kind, AppSourceKind::AppxPackage);
        assert!(!source.source_key.trim().is_empty(), "Store 来源键不得为空");
        assert!(rec.is_appx, "Store 记录 is_appx 必须为 true");
        assert!(
            !rec.product_code.trim().is_empty(),
            "Store 记录须有 FamilyName"
        );
    }
}

/// 断言 `IconProvider` 的缓存目录与图标数据不变量。
pub fn assert_icon_provider_contract(provider: &dyn IconProvider) {
    let dir = provider.cache_dir();
    assert!(!dir.as_os_str().is_empty(), "图标缓存目录不得为空");
    assert!(dir.is_absolute(), "图标缓存目录应位于数据根下且为绝对路径");
    let missing = IconSpec {
        source_type: "exe".to_string(),
        source_path: "C:\\__ru_contract_missing__\\no_such_file.exe".to_string(),
        index: 0,
        size: 32,
    };
    if let Some(icon) = provider.extract_icon(&missing) {
        assert_icon_data_contract(&icon);
    }
}

/// 校验 [`IconData`] 的像素长度与缓存键格式。
pub fn assert_icon_data_contract(icon: &IconData) {
    assert!(icon.width > 0 && icon.height > 0, "图标尺寸须为正数");
    assert_eq!(
        icon.rgba.len(),
        usize::try_from(icon.width)
            .unwrap_or(0)
            .saturating_mul(usize::try_from(icon.height).unwrap_or(0))
            .saturating_mul(4),
        "RGBA8 像素数须等于 width * height * 4"
    );
    assert!(
        icon.cache_key.starts_with("sha256:"),
        "缓存键须为 sha256 前缀"
    );
}

/// 断言 `PlatformProvider` 的能力、时钟与路径不变量（ADR-010）。
pub fn assert_platform_contract(provider: &dyn PlatformProvider, expect_windows_paths: bool) {
    let caps = provider.capabilities();
    assert!(
        caps.registry_uninstall,
        "受支持系统须具备注册表卸载键读取能力"
    );
    assert!(
        !caps.read_only || caps.registry_uninstall,
        "只读形态仍可读取注册表"
    );
    if expect_windows_paths {
        let paths = provider.paths();
        assert!(paths.windows_dir.is_absolute(), "WINDIR 应为绝对路径");
        assert!(paths.system_drive.is_absolute(), "SystemDrive 应为绝对路径");
        assert!(
            provider.clock().now_utc() > 0,
            "系统时钟应返回正的 UTC 毫秒"
        );
    }
}

/// 断言分组枚举与去重键的公共约定（供平台侧复核）。
pub fn assert_group_contract(group: AppGroup, is_appx: bool) {
    assert_eq!(
        group == AppGroup::Store,
        is_appx,
        "Store 分组与 is_appx 必须等价"
    );
}

/// 校验字符串不含 NUL 或其他控制字符（正常显示字段）。
fn assert_no_control_chars(value: &str, field: &str) {
    assert!(
        !value.chars().any(|c| c.is_control()),
        "{field} 不应含控制字符: {value:?}"
    );
}

fn normalize_name(input: &str) -> String {
    crate::search::normalize::normalize_name(input)
}
