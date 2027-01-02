// crates/uninstaller-platform/src/paths.rs v0.1.0
//! 运行形态与数据根解析（docs/ARCHITECTURE.md §6.5「路径解析」、PRD FR-12）：
//! 便携模式（exe 同级存在 `portable.flag` 文件或 `data/` 目录）→ `<exe_dir>\data\...`；
//! 安装模式 → `%LOCALAPPDATA%\rust-uninstaller`。判定为纯函数，便于单测与跨平台复用。

use std::path::{Path, PathBuf};

/// 便携模式标记文件名（`docs/ARCHITECTURE.md` §6.5）。
pub const PORTABLE_FLAG: &str = "portable.flag";

/// 便携模式数据目录名（位于 exe 同级）。
pub const PORTABLE_DATA_DIR: &str = "data";

/// 运行形态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    /// 安装模式（默认）：数据根在 `%LOCALAPPDATA%`。
    Installed,
    /// 便携模式：数据根在 `<exe_dir>\data`。
    Portable,
}

/// 数据根解析结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataRoot {
    /// 数据根目录（配置、缓存、日志、图标、trace 的父目录）。
    pub path: PathBuf,
    /// 命中的运行形态。
    pub mode: RunMode,
}

/// 按「标记文件 / 数据目录 / 安装默认」三层顺序解析数据根。
///
/// 便携判定只看文件系统（`portable.flag` 是文件，或 `data` 是目录），不看进程是否提权——
/// 提权状态影响的是只读降级（`docs/ARCHITECTURE.md` §6.5 表格第 3 行），不是数据根选择。
#[must_use]
pub fn resolve_data_root(exe_dir: &Path, local_app_data: &Path) -> DataRoot {
    let portable_root = exe_dir.join(PORTABLE_DATA_DIR);
    if exe_dir.join(PORTABLE_FLAG).is_file() || portable_root.is_dir() {
        return DataRoot {
            path: portable_root,
            mode: RunMode::Portable,
        };
    }
    DataRoot {
        path: local_app_data.join("rust-uninstaller"),
        mode: RunMode::Installed,
    }
}

#[cfg(test)]
mod tests {
    use super::{resolve_data_root, RunMode};
    use std::fs;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ru-paths-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("创建临时目录");
        dir
    }

    #[test]
    fn installed_mode_when_no_marker() {
        let exe = temp_dir("installed");
        let lad = temp_dir("lad");
        let root = resolve_data_root(&exe, &lad);
        assert_eq!(root.mode, RunMode::Installed);
        assert_eq!(root.path, lad.join("rust-uninstaller"));
    }

    #[test]
    fn portable_flag_file_wins() {
        let exe = temp_dir("flag");
        let lad = temp_dir("flaglad");
        fs::write(exe.join("portable.flag"), b"").expect("写标记文件");
        let root = resolve_data_root(&exe, &lad);
        assert_eq!(root.mode, RunMode::Portable);
        assert_eq!(root.path, exe.join("data"));
    }

    #[test]
    fn existing_data_dir_switches_to_portable() {
        let exe = temp_dir("datadir");
        let lad = temp_dir("datadirlad");
        fs::create_dir_all(exe.join("data")).expect("建 data 目录");
        let root = resolve_data_root(&exe, &lad);
        assert_eq!(root.mode, RunMode::Portable);
        assert_eq!(root.path, exe.join("data"));
    }

    #[test]
    fn data_file_without_dir_is_installed() {
        let exe = temp_dir("datafile");
        let lad = temp_dir("datafilelad");
        fs::write(exe.join("data"), b"not a dir").expect("写同名文件");
        let root = resolve_data_root(&exe, &lad);
        assert_eq!(root.mode, RunMode::Installed);
        assert_eq!(root.path, lad.join("rust-uninstaller"));
    }
}
