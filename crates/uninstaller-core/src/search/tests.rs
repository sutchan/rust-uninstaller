// crates/uninstaller-core/src/search/tests.rs v0.1.0
//! 归一化与去重指纹单测（`docs/ARCHITECTURE.md` §15.4 单测基准用例）。

use super::dedup::{
    app_id_for, app_id_from_canonical, backup_file_name, icon_cache_key, DedupAnchor, DedupKey,
};
use super::normalize::{normalize_name, normalize_path_for_compare};

#[test]
fn chinese_name_with_empty_publisher_yields_valid_uuid() {
    let id = app_id_for("微信", None, None, None);
    assert_eq!(id.len(), 36);
    // 版本位为 4、变体位为 8/9/a/b
    let parts: Vec<&str> = id.split('-').collect();
    assert_eq!(parts.len(), 5);
    assert!(parts[2].starts_with('4'), "版本位缺失: {id}");
    assert!(
        matches!(&parts[3][..1], "8" | "9" | "a" | "b"),
        "变体位非法: {id}"
    );
    // 空发布者与显式空串等价，且与 "unknown" 不同（不写 unknown）
    assert_eq!(id, app_id_for("微信", Some(""), None, None));
    assert_ne!(id, app_id_for("微信", Some("unknown"), None, None));
}

#[test]
fn whitespace_and_case_folding_yield_same_app_id() {
    let a = app_id_for(
        "Example Studio 2026",
        Some("Example Corp"),
        Some("{11111111-2222-3333-4444-555555555555}"),
        None,
    );
    let b = app_id_for(
        "  example   STUDIO 2026 ",
        Some("example corp"),
        Some("{11111111-2222-3333-4444-555555555555}"),
        None,
    );
    assert_eq!(a, b, "空白折叠 + 小写化后应得到相同 AppId");
}

#[test]
fn product_code_and_install_path_anchors_differ() {
    let with_pc = app_id_for(
        "Example App",
        Some("Example Corp"),
        Some("{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}"),
        None,
    );
    let with_loc = app_id_for(
        "Example App",
        Some("Example Corp"),
        None,
        Some("C:\\Program Files\\Example"),
    );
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
    // 零宽字符、全角字母与单元分隔符 U+001F 均被剥离，不产生分隔符注入
    let dirty = "Ex\u{200B}ample\u{FF21}pp\u{1F}";
    let clean = "ExampleApp";
    assert_eq!(normalize_name(dirty), normalize_name(clean));
    assert_eq!(normalize_name(clean), "exampleapp");
    // 全角空格转半角并按空白折叠为单个空格
    assert_eq!(normalize_name("Example\u{3000}App"), "example app");
    assert_eq!(
        app_id_for("Example\u{200B}App", Some("Example Corp"), None, None),
        app_id_for("ExampleApp", Some("Example Corp"), None, None)
    );
    // 名称里注入 U+001F 不会改变字段数：仍等于清理后的输入
    assert_eq!(
        app_id_for("A\u{1F}B", None, None, None),
        app_id_for("AB", None, None, None)
    );
}

#[test]
fn canonical_string_has_fixed_three_fields() {
    let key = DedupKey::new("App", None, DedupAnchor::None);
    let canonical = key.canonical_string();
    assert_eq!(
        canonical.matches('\u{1F}').count(),
        2,
        "分隔符固定为 2 个（3 字段）"
    );
    assert_eq!(canonical, "app\u{1F}\u{1F}none");
    let key2 = DedupKey::new("App", Some("Pub"), DedupAnchor::select(None, None));
    assert_eq!(key2.anchor, DedupAnchor::None);
    assert_eq!(key2.app_id(), key2.app_id(), "AppId 必须确定");
}

#[test]
fn path_compare_key_normalizes_prefix_separators_and_case() {
    assert_eq!(
        normalize_path_for_compare(r"\\?\C:\Program Files\App\"),
        "c:\\program files\\app"
    );
    assert_eq!(
        normalize_path_for_compare("C:/Program Files//App/"),
        "c:\\program files\\app"
    );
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
    assert!(stem
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));

    let key = icon_cache_key("exe", r"C:\App\app.exe", 0, 32);
    assert!(key.starts_with("sha256:"));
    assert!(key.ends_with(":32"));
    let hex = key.trim_start_matches("sha256:").trim_end_matches(":32");
    assert_eq!(hex.len(), 16);
    assert!(hex
        .chars()
        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    assert_eq!(key, icon_cache_key("exe", r"C:\App\app.exe", 0, 32));
}

/// 黄金向量：把「哈希输入如何拼接、截断几位、置位规则」冻结为可回归的数据契约。
///
/// 冻结来源：2026-12-31 以当前实现运行本用例得到的输出，并经独立的 `sha256` 复核
/// （`docs/ARCHITECTURE.md` §15.4 哈希表、`docs/DATA-MODEL.md` §3.1 AppId 算法、§2.3 备份/图标键）。
///
/// 升级约定：若算法**有意**变更（分隔符、字段顺序、截断长度、置位规则），必须同时
/// 升级产品版本号、同步 `docs/DATA-MODEL.md` §3.1 的 AppId 稳定性约定并重冻下列期望值；
/// 禁止仅为让用例变绿而覆盖期望值。
#[test]
fn golden_vectors_freeze_hash_contracts() {
    // ① 空发布者 + 无锚点：canonical 固定三字段、两个 U+001F，空字段以空串占位
    assert_eq!(
        app_id_from_canonical("app\u{1F}\u{1F}none"),
        "c1f603a0-f231-489f-a4a4-1f69276ac46e"
    );

    // ② 大小写与空白折叠后必须收敛到同一 canonical，并产出同一 AppId
    let key = DedupKey::new(
        "  Example  Studio 2026 ",
        Some("EXAMPLE CORP"),
        DedupAnchor::None,
    );
    assert_eq!(
        key.canonical_string(),
        "example studio 2026\u{1F}example corp\u{1F}none"
    );
    assert_eq!(key.app_id(), "a327ad87-9ee3-41a3-bcec-f03e5857b7a1");
    assert_eq!(
        app_id_for("Example Studio 2026", Some("example corp"), None, None),
        "a327ad87-9ee3-41a3-bcec-f03e5857b7a1"
    );

    // ③ 安装路径锚点：`/`→`\`、折叠重复分隔符、去尾 `\` 后进入 `loc:` 段
    assert_eq!(
        app_id_for(
            "Example Studio 2026",
            Some("Example Corp"),
            None,
            Some("C:/Program Files//Example/")
        ),
        "329bbc5c-ea53-4e05-87d7-e9fa1f5ac0e9"
    );

    // ④ 备份文件名（`sha256` 前 4 字节）与图标缓存键（`+` 连接 4 段、前 8 字节）
    assert_eq!(
        backup_file_name(12, r"HKCU\Software\Example"),
        "12-d12e6529.reg"
    );
    assert_eq!(
        icon_cache_key("exe", r"C:\App\app.exe", 0, 32),
        "sha256:75487d9fd7da55de:32"
    );
}
