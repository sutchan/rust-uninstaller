// crates/uninstaller-core/src/search/tests.rs v0.1.0
//! 归一化与去重指纹单测（`docs/ARCHITECTURE.md` §15.4 单测基准用例）。

use super::dedup::{DedupAnchor, DedupKey, app_id_for, backup_file_name, icon_cache_key};
use super::normalize::{normalize_name, normalize_path_for_compare};

#[test]
fn chinese_name_with_empty_publisher_yields_valid_uuid() {
    let id = app_id_for("微信", None, None, None);
    assert_eq!(id.len(), 36);
    // 版本位为 4、变体位为 8/9/a/b
    let parts: Vec<&str> = id.split('-').collect();
    assert_eq!(parts.len(), 5);
    assert!(parts[2].starts_with('4'), "版本位缺失: {id}");
    assert!(matches!(&parts[3][..1], "8" | "9" | "a" | "b"), "变体位非法: {id}");
    // 空发布者与显式空串等价，且与 "unknown" 不同（不写 unknown）
    assert_eq!(id, app_id_for("微信", Some(""), None, None));
    assert_ne!(id, app_id_for("微信", Some("unknown"), None, None));
}

#[test]
fn whitespace_and_case_folding_yield_same_app_id() {
    let a = app_id_for("Example Studio 2026", Some("Example Corp"), Some("{11111111-2222-3333-4444-555555555555}"), None);
    let b = app_id_for("  example   STUDIO 2026 ", Some("example corp"), Some("{11111111-2222-3333-4444-555555555555}"), None);
    assert_eq!(a, b, "空白折叠 + 小写化后应得到相同 AppId");
}

#[test]
fn product_code_and_install_path_anchors_differ() {
    let with_pc = app_id_for("Example App", Some("Example Corp"), Some("{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}"), None);
    let with_loc = app_id_for("Example App", Some("Example Corp"), None, Some("C:\\Program Files\\Example"));
    let bare = app_id_for("Example App", Some("Example Corp"), None, None);
    assert_ne!(with_pc, with_loc);
    assert_ne!(with_pc, bare);
    assert_ne!(with_loc, bare);
    // 锚点优先级：ProductCode 存在时忽略安装路径
    let pc_with_loc = app_id_for(
        "Example App",
        Some("Example Corp"),
        Some("{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}"),
        Some("C:\\Program Files\\Example"),
    );
    assert_eq!(with_pc, pc_with_loc);
}

#[test]
fn zero_width_and_fullwidth_and_separator_injection_are_stripped() {
    // 零宽字符、全角空格、全角字母与单元分隔符 U+001F 均不产生分隔符注入
    let dirty = "Ex\u{200B}amp\u{3000}le\u{FF21}pp\u{1F}";
    let clean = "ExampleApp";
    assert_eq!(normalize_name(dirty), normalize_name(clean));
    assert_eq!(
        app_id_for("Example\u{200B}App", Some("Example Corp"), None, None),
        app_id_for("ExampleApp", Some("Example Corp"), None, None)
    );
    // 名称里注入 U+001F 不会改变字段数：仍等于清理后的输入
    assert_eq!(app_id_for("A\u{1F}B", None, None, None), app_id_for("AB", None, None, None));
}

#[test]
fn canonical_string_has_fixed_three_fields() {
    let key = DedupKey::new("App", None, DedupAnchor::None);
    let canonical = key.canonical_string();
    assert_eq!(canonical.matches('\u{1F}').count(), 2, "分隔符固定为 2 个（3 字段）");
    assert_eq!(canonical, "app\u{1F}\u{1F}none");
    let key2 = DedupKey::new("App", Some("Pub"), DedupAnchor::select(None, None));
    assert_eq!(key2.anchor, DedupAnchor::None);
    assert_eq!(key2.app_id(), key2.app_id(), "AppId 必须确定");
}

#[test]
fn path_compare_key_normalizes_prefix_separators_and_case() {
    assert_eq!(normalize_path_for_compare(r"\\?\C:\Program Files\App\"), "c:\\program files\\app");
    assert_eq!(normalize_path_for_compare("C:/Program Files//App/"), "c:\\program files\\app");
    assert_eq!(normalize_path_for_compare(r"C:\"), "c:");
    assert_eq!(normalize_path_for_compare("  \"C:\\App\"  "), "c:\\app");
    assert_eq!(
        normalize_path_for_compare(r"\\?\C:\Program Files\App"),
        normalize_path_for_compare("c:/program files/app")
    );
}

#[test]
fn derived_hash_helpers_follow_documented_formats() {
    let backup = backup_file_name(12, r"HKCU\Software\Example");
    assert!(backup.starts_with("12-"), "备份名必须以序号开头: {backup}");
    assert!(backup.ends_with(".reg"));
    // sha256 前 8 位十六进制：`12-xxxxxxxx.reg`
    let stem = backup.trim_start_matches("12-").trim_end_matches(".reg");
    assert_eq!(stem.len(), 8);
    assert!(stem.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));

    let key = icon_cache_key("exe", r"C:\App\app.exe", 0, 32);
    assert!(key.starts_with("sha256:"));
    assert!(key.ends_with(":32"));
    let hex = key.trim_start_matches("sha256:").trim_end_matches(":32");
    assert_eq!(hex.len(), 16);
    assert!(hex.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    assert_eq!(key, icon_cache_key("exe", r"C:\App\app.exe", 0, 32));
}
