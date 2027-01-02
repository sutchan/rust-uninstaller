// crates/uninstaller-platform/src/db/journal.rs v0.1.0
//! SQLite 日志模式（TC-DB-004）：WAL 不可用时回退 `DELETE` 并记 Info `db.journal_fallback`。
//!
//! FAT32/exFAT U 盘、只读介质与内存库都可能拒绝 WAL；此时写入仍可用，
//! 只是并发能力下降，故按「降级不中断」处理并留下可检索日志。

use uninstaller_core::errors::CoreError;

use super::error::db_error;
use super::SqliteStore;

impl SqliteStore {
    /// 优先 WAL；实际返回值非 `wal` 时回退 `DELETE` 并记 Info。
    pub fn apply_journal(&self) -> Result<(), CoreError> {
        let conn = self.lock_conn()?;
        let requested: String = conn
            .pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))
            .map_err(|e| db_error("pragma_journal", "journal_mode", &e))?;
        if requested.eq_ignore_ascii_case("wal") {
            return Ok(());
        }
        let actual: String = conn
            .pragma_update_and_check(None, "journal_mode", "DELETE", |row| row.get(0))
            .map_err(|e| db_error("pragma_journal", "journal_mode", &e))?;
        tracing::info!(
            code = "db.journal_fallback",
            requested = requested.as_str(),
            actual = actual.as_str(),
            "SQLite 日志模式回退为 DELETE"
        );
        Ok(())
    }

    /// 当前日志模式（`wal` / `delete` / `memory` …），供门禁与自检读取。
    pub fn journal_mode(&self) -> Result<String, CoreError> {
        let conn = self.lock_conn()?;
        conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .map_err(|e| db_error("query_journal", "journal_mode", &e))
    }
}
