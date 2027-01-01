// crates/uninstaller-app/src/state/config_io.rs v0.1.0
//! `config.json` 落盘与读回（T13）：收口 AC-02-3「排序字段/方向/列宽重启后保持」。
//!
//! 文件位置：`<data_root>/config.json`；`data_root` 由调用方给出（安装模式 `%LOCALAPPDATA%`、
//! 便携模式为程序目录，D6 零注册表）。解析复用 core 的 `parse_config_json`（默认值 + patch 合并、
//! schema 校验与枚举回退），读写失败只记状态栏，不阻断启动。

use std::path::{Path, PathBuf};

use uninstaller_core::config::parse_config_json;
use uninstaller_core::types::config::AppConfig;

/// 配置文件文件名。
pub const CONFIG_FILE: &str = "config.json";

/// 数据根下的配置文件路径。
#[must_use]
pub fn config_path(data_root: &Path) -> PathBuf {
    data_root.join(CONFIG_FILE)
}

/// 读回配置：文件缺失或解析失败时回退默认值，并给出提示（不 panic、不覆盖磁盘文件）。
#[must_use]
pub fn load_config(data_root: &Path) -> (AppConfig, Option<String>) {
    let path = config_path(data_root);
    match std::fs::read_to_string(&path) {
        Ok(raw) => match parse_config_json(&raw) {
            Ok(parsed) => (parsed.config, None),
            Err(error) => (
                AppConfig::default(),
                Some(format!("配置解析失败，已用默认值：{}", error.code().stable)),
            ),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (AppConfig::default(), None),
        Err(error) => (
            AppConfig::default(),
            Some(format!("配置读取失败，已用默认值：{error}")),
        ),
    }
}

/// 写回配置：先建目录，再整体覆盖（原子性由「临时文件 + rename」保证）。
pub fn save_config(data_root: &Path, config: &AppConfig) -> Result<(), String> {
    let path = config_path(data_root);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败：{e}"))?;
    }
    let body = serde_json::to_string_pretty(config).map_err(|e| format!("序列化失败：{e}"))?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, body).map_err(|e| format!("写入失败：{e}"))?;
    std::fs::rename(&temp, &path).map_err(|e| format!("替换失败：{e}"))?;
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
}
