// crates/uninstaller-platform/src/db/recover.rs v0.1.0
//! 损坏缓存文件的磁盘隔离（TC-DB-001/008）：改名保留证据并清理 WAL 伴生文件。

use std::path::{Path, PathBuf};

use uninstaller_core::errors::{CoreError, ErrorCode};

/// 把损坏的缓存文件改名隔离（连同 `-wal`/`-shm` 伴生文件），返回备份路径。
pub(super) fn quarantine(path: &Path) -> Result<PathBuf, CoreError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let name = path.file_name().map_or_else(
        || "apps_cache.db".to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let backup = path.with_file_name(format!("{name}.corrupt.{stamp}"));
    std::fs::rename(path, &backup).map_err(|e| {
        CoreError::new(
            ErrorCode::new("db.error", 0),
            "db_quarantine",
            path.to_string_lossy().as_ref(),
            "hint.refresh_list",
            format!("损坏缓存文件重命名失败：{e}"),
        )
    })?;
    for sidecar in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(path.with_file_name(format!("{name}{sidecar}")));
    }
    Ok(backup)
}
