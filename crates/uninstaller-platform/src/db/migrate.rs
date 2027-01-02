// crates/uninstaller-platform/src/db/migrate.rs v0.1.0
//! schema 迁移（TC-DB-002）：单事务顺序执行，失败回滚且不升版本号。

use rusqlite::Connection;
use uninstaller_core::errors::{CoreError, ErrorCode};

use super::error::db_error;
use super::schema;
use super::SUPPORTED_USER_VERSION;

/// 一步迁移：把库升到 `to_version`，`steps` 按顺序在同一事务内执行。
pub struct Migration {
    /// 目标 `PRAGMA user_version`。
    pub to_version: i64,
    /// 该版本要执行的 DDL/DML（顺序敏感）。
    pub steps: &'static [&'static str],
}

/// 全部迁移，按 `to_version` 升序（v0 → v1 建表，v1 → v2 加排序索引）。
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        to_version: 1,
        steps: &[schema::APPS_CACHE_DDL],
    },
    Migration {
        to_version: 2,
        steps: &[schema::MIGRATE_V2_SIZE_INDEX],
    },
];

impl super::SqliteStore {
    /// 把库迁移到 [`SUPPORTED_USER_VERSION`]，已在目标版本则直接返回。
    ///
    /// 判据（TC-DB-002）：所有步骤与 `user_version` 的更新在**同一事务**内，失败即回滚，
    /// 不留下「表改了但版本号没升」的半成品；失败稳定码为 `db.migration_failed`，
    /// 调用方据此降级为只读并提示导出日志。
    pub fn migrate(&self) -> Result<i64, CoreError> {
        let mut conn = self.lock_conn()?;
        let from = read_user_version(&conn)?;
        if from >= SUPPORTED_USER_VERSION {
            return Ok(from);
        }
        let tx = conn
            .transaction()
            .map_err(|e| db_error("begin_migration", "apps_cache", &e))?;
        let mut target = from;
        for migration in MIGRATIONS.iter().filter(|m| m.to_version > from) {
            let mut failed = None;
            for step in migration.steps {
                if let Err(err) = tx.execute_batch(step) {
                    failed = Some(migration_error(migration.to_version, &err));
                    break;
                }
            }
            if failed.is_none() {
                if let Err(err) = tx.pragma_update(None, "user_version", migration.to_version) {
                    failed = Some(migration_error(migration.to_version, &err));
                }
            }
            if let Some(error) = failed {
                if let Err(err) = tx.rollback() {
                    tracing::warn!(error = %err, "迁移回滚失败，事务将在丢弃连接时结束");
                }
                tracing::warn!(
                    code = "db.migration_failed",
                    to_version = migration.to_version,
                    from,
                    "apps_cache 迁移失败，已回滚"
                );
                return Err(error);
            }
            target = migration.to_version;
        }
        tx.commit()
            .map_err(|e| db_error("commit_migration", "apps_cache", &e))?;
        tracing::info!(from, target, "apps_cache schema 已迁移");
        Ok(target)
    }
}

fn read_user_version(conn: &Connection) -> Result<i64, CoreError> {
    conn.pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|e| db_error("pragma_user_version", "user_version", &e))
}

fn migration_error(to_version: i64, err: &rusqlite::Error) -> CoreError {
    CoreError::new(
        ErrorCode::new("db.migration_failed", 0x8000_0006),
        "migrate",
        "apps_cache",
        "hint.none",
        format!("迁移到 schema v{to_version} 失败（已回滚）: {err}"),
    )
}
