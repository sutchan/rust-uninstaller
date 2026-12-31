use super::{parse_config_json, CONFIG_SCHEMA_VERSION};
use crate::errors::ErrorCode;
use crate::types::config::{AppConfig, Language, ThemeMode, ToolbarPosition};
use crate::types::config_sections::LogLevel;

#[test]
fn empty_object_yields_defaults_without_issues() {
    let parsed = parse_config_json("{}").expect("空对象应可解析");
    assert_eq!(parsed.config, AppConfig::default());
    assert!(parsed.issues.is_empty());
    assert_eq!(parsed.config.schema_version, CONFIG_SCHEMA_VERSION);
    assert_eq!(parsed.config.language, Language::ZhCn);
    assert_eq!(parsed.config.theme, ThemeMode::System);
    assert_eq!(parsed.config.toolbar_position, ToolbarPosition::Top);
    assert!(!parsed.config.telemetry.enabled);
}

#[test]
fn default_config_serializes_all_documented_fields() {
    let json = serde_json::to_value(AppConfig::default()).expect("默认配置应可序列化");
    let obj = json.as_object().expect("配置应为对象");
    for key in [
        "schema_version",
        "language",
        "theme",
        "toolbar_position",
        "show_secondary_toolbar",
        "sorting",
        "columns",
        "window",
        "timeouts",
        "logging",
        "cleanup",
        "exclusions",
        "scan",
        "ui",
        "network",
        "tracing",
        "telemetry",
        "auto",
    ] {
        assert!(obj.contains_key(key), "缺少字段 {key}");
    }
    assert_eq!(obj["language"], "zh-CN");
}

#[test]
fn invalid_language_falls_back_to_zh_cn_with_warn_code() {
    let parsed = parse_config_json(r#"{"language":"zh-TW","theme":"dark"}"#).expect("应容错解析");
    assert_eq!(parsed.config.language, Language::ZhCn);
    assert_eq!(parsed.config.theme, ThemeMode::Dark);
    let issue = parsed.issues.first().expect("应记录语言回退");
    assert_eq!(issue.code, ErrorCode::CONFIG_LANGUAGE_INVALID);
    assert_eq!(issue.field, "language");
    assert_eq!(issue.level, LogLevel::Warn);
}

#[test]
fn invalid_theme_position_and_sorting_fall_back_with_issues() {
    let raw = r#"{"theme":"midnight","toolbar_position":"left","sorting":{"field":"name","direction":"up"}}"#;
    let parsed = parse_config_json(raw).expect("应容错解析");
    assert_eq!(parsed.config.theme, ThemeMode::System);
    assert_eq!(parsed.config.toolbar_position, ToolbarPosition::Top);
    assert_eq!(parsed.config.sorting, AppConfig::default().sorting);
    let fields: Vec<&str> = parsed.issues.iter().map(|i| i.field).collect();
    assert_eq!(fields, vec!["theme", "toolbar_position", "sorting"]);
    assert!(parsed
        .issues
        .iter()
        .all(|i| i.code == ErrorCode::CONFIG_PARSE_FAILED));
}

#[test]
fn nested_partial_objects_merge_with_defaults() {
    let parsed =
        parse_config_json(r#"{"timeouts":{"uninstaller_secs":60},"scan":{"include_store":false}}"#)
            .expect("应容错解析");
    assert_eq!(parsed.config.timeouts.uninstaller_secs, 60);
    assert_eq!(parsed.config.timeouts.trace_secs, 1800);
    assert_eq!(parsed.config.timeouts.size_estimate_ms, 2000);
    assert!(!parsed.config.scan.include_store);
    assert_eq!(parsed.config.scan.recent_install_days, 30);
}

#[test]
fn unknown_keys_are_ignored_and_valid_values_kept() {
    let parsed = parse_config_json(
        r#"{"future_key":1,"language":"zh-Hant","cleanup":{"quarantine_files":true}}"#,
    )
    .expect("应容错解析");
    assert_eq!(parsed.config.language, Language::ZhHant);
    assert!(parsed.config.cleanup.quarantine_files);
    assert!(parsed.config.cleanup.backup_registry);
    assert!(parsed.issues.is_empty());
}

#[test]
fn telemetry_true_is_forced_back_to_false() {
    let parsed = parse_config_json(r#"{"telemetry":{"enabled":true}}"#).expect("应容错解析");
    assert!(!parsed.config.telemetry.enabled);
    assert_eq!(parsed.issues.len(), 1);
    assert_eq!(parsed.issues[0].field, "telemetry.enabled");
}

#[test]
fn malformed_json_and_newer_schema_are_reported() {
    let bad = parse_config_json("{not json").expect_err("语法错误应报错");
    assert_eq!(bad.code(), ErrorCode::CONFIG_PARSE_FAILED);
    assert_eq!(bad.code().stable, "config.parse_failed");
    let newer = parse_config_json(r#"{"schema_version":999}"#).expect_err("过高版本应报错");
    assert_eq!(newer.code(), ErrorCode::CONFIG_SCHEMA_TOO_NEW);
    let root = parse_config_json("[1,2]").expect_err("根非对象应报错");
    assert_eq!(root.code(), ErrorCode::CONFIG_PARSE_FAILED);
}

#[test]
fn wrong_field_type_is_parse_failed_not_panic() {
    let err = parse_config_json(r#"{"timeouts":{"uninstaller_secs":"soon"}}"#)
        .expect_err("类型错误应报错");
    assert_eq!(err.code(), ErrorCode::CONFIG_PARSE_FAILED);
}
