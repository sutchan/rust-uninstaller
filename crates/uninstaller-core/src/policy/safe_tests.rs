// crates/uninstaller-core/src/policy/safe_tests.rs v0.1.0
//! `SafePath` / `SafeRegKey` 纯词法校验单测（docs/ARCHITECTURE.md §8.3、E-11）。

#![allow(clippy::unwrap_used)]

use super::safe::{SafePath, SafeRegKey};

fn path_err(raw: &str) -> String {
    match SafePath::new(raw) {
        Ok(p) => panic!("应被拒绝但通过: {raw} -> {}", p.as_str()),
        Err(e) => e.code().stable.to_string(),
    }
}

fn key_err(raw: &str) -> String {
    match SafeRegKey::new(raw) {
        Ok(k) => panic!("应被拒绝但通过: {raw} -> {}", k.as_str()),
        Err(e) => e.code().stable.to_string(),
    }
}

#[test]
fn path_normalizes_separators_case_and_trailing_separator() {
    let p = SafePath::new("C:/Program Files/Acme/App/").unwrap();
    assert_eq!(p.as_str(), r"C:\Program Files\Acme\App");
    assert_eq!(p.compare_key(), r"c:\program files\acme\app");
    assert_eq!(p.file_name(), Some("App"));
}

#[test]
fn path_keeps_drive_root_and_handles_long_prefix_and_unc() {
    assert_eq!(SafePath::new("C:\\").unwrap().as_str(), r"C:\");
    let long = SafePath::new(r"\\?\C:\very\long\path").unwrap();
    assert!(long.as_str().starts_with(r"\\?\"));
    assert!(long.compare_key().starts_with(r"c:\very\long\path"));
    let unc = SafePath::new(r"\\server\share\dir\").unwrap();
    assert_eq!(unc.as_str(), r"\\server\share\dir");
    assert_eq!(unc.compare_key(), r"\\server\share\dir");
}

#[test]
fn path_rejects_traversal_escape() {
    // 逃逸出盘符根：被拒绝（policy.path_traversal）
    assert_eq!(path_err(r"C:\..\Windows"), "policy.path_traversal");
    assert_eq!(path_err(r"C:\..\.."), "policy.path_traversal");
    // 未逃逸根的 `..` 按 GetFullPathName 等价规则折叠（§8.3 第 1 步）
    assert_eq!(SafePath::new(r"C:\a\..\b").unwrap().as_str(), r"C:\b");
}

#[test]
fn path_rejects_empty_control_and_invalid_chars() {
    assert_eq!(path_err("   "), "policy.protected_hit");
    assert_eq!(path_err("C:\\a\u{0001}b"), "policy.protected_hit");
    assert_eq!(path_err("C:\\bad|name"), "policy.protected_hit");
    assert_eq!(path_err("C:\\what?.txt"), "policy.protected_hit");
}

#[test]
fn path_rejects_ads_and_reserved_device_names() {
    assert_eq!(
        path_err(r"C:\temp\file.txt:stream"),
        "policy.path_traversal"
    );
    assert_eq!(path_err(r"C:\temp\CON"), "policy.path_traversal");
    assert_eq!(path_err(r"C:\temp\nul.txt"), "policy.path_traversal");
    assert_eq!(path_err(r"C:\temp\COM1"), "policy.path_traversal");
    assert_eq!(path_err(r"C:\temp\LPT9.log"), "policy.path_traversal");
    // 正常名称中包含保留词前缀不受影响
    assert!(SafePath::new(r"C:\temp\console.txt").is_ok());
}

#[test]
fn reg_key_normalizes_root_and_separators() {
    let k = SafeRegKey::new("hklm/software//Acme/App/").unwrap();
    // 根键统一大写，其余段保留原文；比较键整体小写
    assert_eq!(k.as_str(), r"HKLM\software\Acme\App");
    assert_eq!(k.root(), "HKLM");
    assert_eq!(k.compare_key(), r"hklm\software\acme\app");
}

#[test]
fn reg_key_rejects_empty_unknown_root_and_parent_segments() {
    assert_eq!(key_err(""), "policy.protected_hit");
    assert_eq!(key_err(r"XYZ\Software\Foo"), "policy.protected_hit");
    assert_eq!(key_err(r"HKCU\..\Software\Foo"), "policy.path_traversal");
    assert_eq!(key_err("HKCU\\Soft\u{0007}ware"), "policy.protected_hit");
    assert_eq!(key_err(r"HKCU\Software\bad|key"), "policy.protected_hit");
}

#[test]
fn reg_key_accepts_all_documented_roots() {
    for root in ["HKLM", "HKCU", "HKCR", "HKU", "HKCC"] {
        let raw = format!("{root}\\Software\\Acme");
        assert_eq!(SafeRegKey::new(&raw).unwrap().root(), root);
    }
}
