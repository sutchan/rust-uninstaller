// crates/uninstaller-platform/src/contract_tests.rs v0.1.0
//! L2 平台契约测试（docs/QA-PLAN.md §2.1、§6.1；T09）。
//!
//! 与 core 的 `FakePlatformProvider` 共用同一套断言函数；本机因缺 Windows SDK 无法链接运行，
//! 以 `cargo check --tests --target x86_64-pc-windows-msvc` 完成类型检查，运行判据受阻如实记录。

#![allow(clippy::unwrap_used)]

use uninstaller_core::provider::contract_tests::{
    assert_app_source_contract, assert_icon_provider_contract, assert_platform_contract,
};
use uninstaller_core::provider::{AppSourceProvider, IconProvider, PlatformProvider};

use crate::WindowsProvider;

#[test]
fn windows_provider_satisfies_shared_l2_source_contract() {
    let provider = WindowsProvider::new();
    assert_app_source_contract(&provider as &dyn AppSourceProvider, true);
}

#[test]
fn windows_provider_satisfies_shared_l2_icon_and_platform_contract() {
    let provider = WindowsProvider::new();
    assert_icon_provider_contract(&provider as &dyn IconProvider);
    assert_platform_contract(&provider as &dyn PlatformProvider, true);
}
