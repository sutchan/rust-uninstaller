// crates/uninstaller-core/src/config/mod.rs v0.1.0
//! 配置模型辅助：字段级默认、枚举容错与损坏恢复（docs/DATA-MODEL.md §2.9、§6.2）。
//!
//! core 只做**纯解析/校验**（不读写文件）：`ConfigService` 的文件 I/O 与坏文件备份
//! （`config.corrupt.<ts>.json`）由 app 层完成；本模块返回解析结果 + 需记 Warn 的问题列表，
//! 不静默吞掉任何回退（docs/IMPLEMENTATION-SPEC.md §8.3「禁止静默失败」）。

use serde_json::Value;

use crate::errors::{CoreError, ErrorCode};
use crate::i18n::validate_language;
use crate::types::config::AppConfig;
use crate::types::config_sections::LogLevel;

/// 当前配置 schema 版本（`schema_version` 高于此值 → `config.schema_too_new`，不破坏原文件）。
pub const CONFIG_SCHEMA_VERSION: u32 = 1;

/// 配置文件名（相对数据根；不落绝对路径，ADR-004）。
pub const CONFIG_FILE_NAME: &str = "config.json";

/// 解析期发现的问题（调用方按 `level` 记日志，如 Warn `config.language_invalid`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigIssue {
    /// 稳定错误码（如 `config.language_invalid`、`config.parse_failed`）。
    pub code: ErrorCode,
    /// 建议日志级别（枚举回退与类型回退均为 Warn）。
    pub level: LogLevel,
    /// 出问题的顶层字段名（如 `"language"`）。
    pub field: &'static str,
    /// 人话说明（排障用）。
    pub message: String,
}

/// 容错解析结果：回退后的完整配置 + 需记日志的问题列表。
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedConfig {
    /// 合并默认值并修正非法枚举后的配置。
    pub config: AppConfig,
    /// 解析期问题（按发现顺序）。
    pub issues: Vec<ConfigIssue>,
}

/// 容错解析 `config.json` 文本。
///
/// 规则（docs/DATA-MODEL.md §2.9）：
/// 1. JSON 语法错误 / 根不是对象 / 字段类型无法解析 → `Err(config.parse_failed)`；
/// 2. `schema_version` 高于 [`CONFIG_SCHEMA_VERSION`] → `Err(config.schema_too_new)`；
/// 3. 缺失字段按 `AppConfig::default()` 字段级补齐（嵌套对象递归合并）；
/// 4. `language` 非法（未知代码/大小写变体/空串/非字符串）→ 回退 `zh-CN` + `config.language_invalid`；
/// 5. `theme` / `toolbar_position` / `sorting` 非法 → 该字段回退默认值 + `config.parse_failed`；
/// 6. `telemetry.enabled` 恒为 `false`（NFR-08）——被写为 `true` 时回正并记问题。
pub fn parse_config_json(raw: &str) -> Result<ParsedConfig, CoreError> {
    let value: Value = serde_json::from_str(raw).map_err(|e| parse_error(e.to_string()))?;
    let obj = value.as_object().ok_or_else(|| parse_error("配置根必须是 JSON 对象".to_string()))?;
    if let Some(version) = obj.get("schema_version").and_then(Value::as_u64) {
        if version > u64::from(CONFIG_SCHEMA_VERSION) {
            return Err(CoreError::new(
                ErrorCode::CONFIG_SCHEMA_TOO_NEW,
                "config_load",
                CONFIG_FILE_NAME,
                "hint.upgrade_app",
                format!("schema_version {version} 高于程序支持的 {CONFIG_SCHEMA_VERSION}"),
            ));
        }
    }
    let mut base = serde_json::to_value(AppConfig::default()).map_err(|e| parse_error(e.to_string()))?;
    let mut patch = Value::Object(obj.clone());
    let mut issues = Vec::new();
    sanitize_enums(&mut patch, &mut issues);
    merge_value(&mut base, &patch);
    let mut config: AppConfig = serde_json::from_value(base).map_err(|e| parse_error(e.to_string()))?;
    // 遥测恒关闭（NFR-08）：不接受 `true`
    if config.telemetry.enabled {
        config.telemetry.enabled = false;
        issues.push(ConfigIssue {
            code: ErrorCode::CONFIG_PARSE_FAILED,
            level: LogLevel::Warn,
            field: "telemetry.enabled",
            message: "遥测恒为关闭，已回正为 false".to_string(),
        });
    }
    Ok(ParsedConfig { config, issues })
}

/// 校验并剔除非法枚举字段（剔除后由默认值补齐）。
fn sanitize_enums(patch: &mut Value, issues: &mut Vec<ConfigIssue>) {
    let Some(obj) = patch.as_object_mut() else { return };
    if let Some(lang) = obj.get("language") {
        let raw = lang.as_str().unwrap_or("");
        let selection = validate_language(raw);
        if selection.invalid {
            obj.remove("language");
            issues.push(ConfigIssue {
                code: ErrorCode::CONFIG_LANGUAGE_INVALID,
                level: LogLevel::Warn,
                field: "language",
                message: format!("语言值 {lang} 非法，已回退 {}", selection.locale.code()),
            });
        }
    }
    if let Some(theme) = obj.get("theme") {
        let ok = matches!(theme.as_str(), Some("light" | "dark" | "system"));
        if !ok {
            obj.remove("theme");
            issues.push(enum_issue("theme", theme));
        }
    }
    if let Some(pos) = obj.get("toolbar_position") {
        let ok = matches!(pos.as_str(), Some("top" | "bottom" | "side"));
        if !ok {
            obj.remove("toolbar_position");
            issues.push(enum_issue("toolbar_position", pos));
        }
    }
    if let Some(sorting) = obj.get("sorting") {
        let ok = sorting.as_object().is_some_and(|s| {
            let field_ok = matches!(s.get("field").and_then(Value::as_str), Some("name" | "size" | "install_date" | "update_date"));
            let dir_ok = matches!(s.get("direction").and_then(Value::as_str), Some("ascending" | "descending"));
            field_ok && dir_ok
        });
        if !ok {
            obj.remove("sorting");
            issues.push(enum_issue("sorting", sorting));
        }
    }
}

/// 构造枚举回退问题（`config.parse_failed`，Warn）。
fn enum_issue(field: &'static str, raw: &Value) -> ConfigIssue {
    ConfigIssue {
        code: ErrorCode::CONFIG_PARSE_FAILED,
        level: LogLevel::Warn,
        field,
        message: format!("字段 {field} 取值 {raw} 非法，已回退默认值"),
    }
}

/// 递归合并：对象按键合并、标量/数组整体覆盖（未知键不进入基础值）。
fn merge_value(base: &mut Value, patch: &Value) {
    match (base, patch) {
        (Value::Object(b), Value::Object(p)) => {
            for (key, val) in p {
                if let Some(slot) = b.get_mut(key) {
                    merge_value(slot, val);
                }
            }
        }
        (b, p) => *b = p.clone(),
    }
}

/// 构造 `config.parse_failed` 错误。
fn parse_error(message: String) -> CoreError {
    CoreError::new(ErrorCode::CONFIG_PARSE_FAILED, "config_parse", CONFIG_FILE_NAME, "hint.check_config", message)
}

#[cfg(test)]
mod tests {
    use super::{CONFIG_SCHEMA_VERSION, parse_config_json};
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
            "schema_version", "language", "theme", "toolbar_position", "show_secondary_toolbar", "sorting",
            "columns", "window", "timeouts", "logging", "cleanup", "exclusions", "scan", "ui", "network",
            "tracing", "telemetry", "auto",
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
        assert!(parsed.issues.iter().all(|i| i.code == ErrorCode::CONFIG_PARSE_FAILED));
    }

    #[test]
    fn nested_partial_objects_merge_with_defaults() {
        let parsed = parse_config_json(r#"{"timeouts":{"uninstaller_secs":60},"scan":{"include_store":false}}"#)
            .expect("应容错解析");
        assert_eq!(parsed.config.timeouts.uninstaller_secs, 60);
        assert_eq!(parsed.config.timeouts.trace_secs, 1800);
        assert_eq!(parsed.config.timeouts.size_estimate_ms, 2000);
        assert!(!parsed.config.scan.include_store);
        assert_eq!(parsed.config.scan.recent_install_days, 30);
    }

    #[test]
    fn unknown_keys_are_ignored_and_valid_values_kept() {
        let parsed = parse_config_json(r#"{"future_key":1,"language":"zh-Hant","cleanup":{"quarantine_files":true}}"#)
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
        let err = parse_config_json(r#"{"timeouts":{"uninstaller_secs":"soon"}}"#).expect_err("类型错误应报错");
        assert_eq!(err.code(), ErrorCode::CONFIG_PARSE_FAILED);
    }
}
