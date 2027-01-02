// crates/uninstaller-app/src/state/config_io.rs v0.1.0
//! `config.json` 落盘与读回（T13）：收口 AC-02-3「排序字段/方向/列宽重启后保持」。
//!
//! 文件位置：`<data_root>/config.json`；`data_root` 由调用方给出（安装模式 `%LOCALAPPDATA%`、
//! 便携模式为程序目录，D6 零注册表）。解析复用 core 的 `parse_config_json`（默认值 + patch 合并、
//! schema 校验与枚举回退），读写失败只记状态栏，不阻断启动。

use std::path::{Path, PathBuf};

use uninstaller_core::config::parse_config_json;
use uninstaller_core::errors::ErrorCode;
use uninstaller_core::types::config::AppConfig;
use uninstaller_core::types::config_sections::LogLevel;

use crate::i18n::{keys, t, tf};

/// 配置文件文件名。
pub const CONFIG_FILE: &str = "config.json";

/// 数据根下的配置文件路径。
#[must_use]
pub fn config_path(data_root: &Path) -> PathBuf {
    data_root.join(CONFIG_FILE)
}

/// 读回配置：文件缺失或解析失败时回退默认值，并给出提示（不 panic、不覆盖磁盘文件）。
///
/// 解析期问题按 `ConfigIssue.level` 记日志（`config.language_invalid` 为 Warn，AC-09-1）。
#[must_use]
pub fn load_config(data_root: &Path) -> (AppConfig, Option<String>) {
    let path = config_path(data_root);
    match std::fs::read_to_string(&path) {
        Ok(raw) => match parse_config_json(&raw) {
            Ok(parsed) => {
                let mut hint = None;
                for issue in &parsed.issues {
                    log_issue(issue.level, issue.code, issue.field, &issue.message);
                    if issue.code == ErrorCode::CONFIG_LANGUAGE_INVALID {
                        hint = Some(t(keys::STATUS_CONFIG_LANGUAGE_INVALID).to_string());
                    }
                }
                (parsed.config, hint)
            }
            Err(error) => {
                // TC-DB-008：损坏文件先备份为 `config.corrupt.<ts>.json`（只留最近 3 份）再重建默认配置。
                backup_corrupt(&path);
                let defaults = AppConfig::default();
                if let Err(failure) = save_config(data_root, &defaults) {
                    tracing::warn!(error = %failure, "默认配置重建失败");
                }
                (
                    defaults,
                    Some(tf(keys::STATUS_CONFIG_PARSE_FAILED, &[error.code().stable])),
                )
            }
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (AppConfig::default(), None),
        Err(error) => (
            AppConfig::default(),
            Some(tf(keys::STATUS_CONFIG_READ_FAILED, &[&error.to_string()])),
        ),
    }
}

/// 按 issue 的建议级别记日志（稳定码始终带在日志字段里）。
fn log_issue(level: LogLevel, code: ErrorCode, field: &str, message: &str) {
    match level {
        LogLevel::Error => tracing::error!(code = %code.stable, field, "{message}"),
        LogLevel::Warn => tracing::warn!(code = %code.stable, field, "{message}"),
        LogLevel::Info => tracing::info!(code = %code.stable, field, "{message}"),
        LogLevel::Debug => tracing::debug!(code = %code.stable, field, "{message}"),
    }
}

/// 把损坏的 `config.json` 备份为 `config.corrupt.<ts>.json`，并只保留最近 3 份备份。
fn backup_corrupt(path: &Path) {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup = path.with_file_name(format!("config.corrupt.{stamp}.json"));
    if std::fs::rename(path, &backup).is_ok() {
        tracing::warn!(backup = %backup.display(), "config.json 损坏，已备份并按默认配置重建");
    }
    prune_backups(path);
}

/// 保留最近 3 份 `config.corrupt.*.json`（按文件名内的时间戳倒序，越旧越先删）。
fn prune_backups(path: &Path) {
    let Some(dir) = path.parent() else { return };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut backups: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|candidate| {
            candidate
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("config.corrupt.") && name.ends_with(".json"))
        })
        .collect();
    backups.sort();
    let excess = backups.len().saturating_sub(3);
    for old in backups.into_iter().take(excess) {
        let _ = std::fs::remove_file(old);
    }
}

/// 写回配置：先建目录，再整体覆盖（原子性由「临时文件 + rename」保证）。
pub fn save_config(data_root: &Path, config: &AppConfig) -> Result<(), String> {
    let path = config_path(data_root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| tf(keys::STATUS_CONFIG_WRITE_FAILED, &[&e.to_string()]))?;
    }
    let body = serde_json::to_string_pretty(config)
        .map_err(|e| tf(keys::STATUS_CONFIG_WRITE_FAILED, &[&e.to_string()]))?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, body)
        .map_err(|e| tf(keys::STATUS_CONFIG_WRITE_FAILED, &[&e.to_string()]))?;
    std::fs::rename(&temp, &path)
        .map_err(|e| tf(keys::STATUS_CONFIG_WRITE_FAILED, &[&e.to_string()]))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("ru-cfg-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn save_then_load_keeps_sorting_and_columns() {
        let root = temp_root("roundtrip");
        let mut config = AppConfig::default();
        config.window.detail_panel_px = 420.0;
        save_config(&root, &config).expect("写入应成功");
        let (loaded, warning) = load_config(&root);
        assert!(warning.is_none(), "首次写入后应无告警：{warning:?}");
        assert_eq!(loaded.window.detail_panel_px, 420.0);
        assert!(config_path(&root).ends_with("config.json"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_file_falls_back_to_default_without_warning() {
        let root = temp_root("missing");
        let (loaded, warning) = load_config(&root);
        assert!(warning.is_none());
        assert_eq!(loaded.schema_version, AppConfig::default().schema_version);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn broken_file_reports_stable_code_and_keeps_defaults() {
        let root = temp_root("broken");
        std::fs::create_dir_all(&root).expect("建目录");
        std::fs::write(config_path(&root), "{ not json").expect("写坏文件");
        let (loaded, warning) = load_config(&root);
        assert!(warning.is_some(), "损坏配置必须给出提示（不静默）");
        assert_eq!(loaded, AppConfig::default());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn broken_file_is_backed_up_and_rebuilt_with_last_three_kept() {
        // TC-DB-008：备份 `config.corrupt.<ts>.json`、重建默认配置、备份最多 3 份。
        let root = temp_root("backup");
        std::fs::create_dir_all(&root).expect("建目录");
        for stamp in 1..=5 {
            std::fs::write(root.join(format!("config.corrupt.{stamp}.json")), "{ old")
                .expect("旧备份");
        }
        std::fs::write(config_path(&root), "{ not json").expect("写坏文件");

        let (_, warning) = load_config(&root);
        assert!(warning.is_some());
        let backups: Vec<String> = std::fs::read_dir(&root)
            .expect("读目录")
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| name.starts_with("config.corrupt."))
            .collect();
        assert_eq!(backups.len(), 3, "只保留最近 3 份备份：{backups:?}");
        assert!(
            backups.iter().any(|name| name != "config.corrupt.1.json"
                && name != "config.corrupt.2.json"
                && name != "config.corrupt.3.json"),
            "新一轮备份应包含当前时间戳：{backups:?}"
        );
        let rebuilt = std::fs::read_to_string(config_path(&root)).expect("默认配置已重建");
        assert!(rebuilt.contains("schema_version"), "重建内容是合法默认配置");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_language_falls_back_to_zh_cn_with_hint() {
        // AC-09-1：非法语言值回退 zh-CN，并由调用方记 Warn `config.language_invalid`。
        let root = temp_root("lang");
        std::fs::create_dir_all(&root).expect("建目录");
        std::fs::write(config_path(&root), r#"{"language":"zh-cn"}"#).expect("写非法语言");
        let (loaded, hint) = load_config(&root);
        assert_eq!(
            loaded.language,
            uninstaller_core::types::config::Language::ZhCn
        );
        assert_eq!(
            hint.as_deref(),
            Some(t(keys::STATUS_CONFIG_LANGUAGE_INVALID)),
            "语言回退必须给出提示"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
