// crates/uninstaller-platform/src/db/mod.rs v0.1.0
//! `DbSink` 的 SQLite 端实现（docs/DATA-MODEL.md §6.1、B-04）。
//!
//! core 不依赖 `rusqlite`；本模块独占 `rusqlite::Connection`，实现 `apps_cache`
//! 的幂等 UPSERT（`ON CONFLICT(id) DO UPDATE`）与 `source_fingerprint TEXT NOT NULL`。

pub mod error;
pub mod journal;
pub mod migrate;
pub mod recover;
pub mod schema;
pub mod sink;
pub mod store;

#[cfg(all(test, feature = "sqlite"))]
mod tests_db;

#[cfg(all(test, feature = "sqlite"))]
mod tests_migrate;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::{Connection, OpenFlags};
use uninstaller_core::errors::{CoreError, ErrorCode};

use self::error::db_error;
use self::recover::quarantine;

/// 本版本支持的 `apps_cache` schema 版本（`PRAGMA user_version`）。
///
/// v1：建表 + 索引；v2：`idx_apps_size`（磁盘占用排序，TC-DB-002 的升级路径）。
pub const SUPPORTED_USER_VERSION: i64 = 2;

/// SQLite 缓存存储（实现 core 的 `DbSink`）。
pub struct SqliteStore {
    conn: Mutex<Connection>,
    /// 只读降级（迁移失败等）：读照常、写跳过（TC-DB-002）。
    read_only: bool,
}

impl SqliteStore {
    /// 打开（或创建）数据库文件并迁移到当前 schema。
    pub fn open(path: &Path) -> Result<Self, CoreError> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| db_error("open", path.to_string_lossy().as_ref(), &e))?;
        let store = Self {
            conn: Mutex::new(conn),
            read_only: false,
        };
        store.apply_schema()?;
        Ok(store)
    }

    /// 打开缓存库；文件损坏时先隔离损坏文件再重建（TC-DB-001）。
    ///
    /// 返回是否发生过隔离（备份路径供日志与提示使用）；父目录缺失、权限不足等
    /// 「无法在磁盘上换文件」的失败不做隔离，原错误照旧上抛。
    pub fn open_or_recover(path: &Path) -> Result<(Self, Option<PathBuf>), CoreError> {
        match Self::open(path) {
            Ok(store) => Ok((store, None)),
            Err(first) => {
                // 更高版本的库（TC-DB-003）与迁移失败（TC-DB-002）绝不隔离重建，否则会毁数据。
                if matches!(
                    first.code().stable,
                    "db.version_newer" | "db.migration_failed"
                ) {
                    return Err(first);
                }
                if !path.is_file() {
                    return Err(first);
                }
                let backup = quarantine(path)?;
                let store = Self::open(path)?;
                Ok((store, Some(backup)))
            }
        }
    }

    /// 只读打开（迁移失败时的降级通路）：不迁移、不改写文件，读缓存照常可用。
    pub fn open_read_only(path: &Path) -> Result<Self, CoreError> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|e| db_error("open_read_only", path.to_string_lossy().as_ref(), &e))?;
        Ok(Self {
            conn: Mutex::new(conn),
            read_only: true,
        })
    }

    /// 是否处于只读降级状态。
    #[must_use]
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// 内存数据库（用于契约测试与无盘降级）。
    pub fn open_in_memory() -> Result<Self, CoreError> {
        let conn =
            Connection::open_in_memory().map_err(|e| db_error("open_in_memory", ":memory:", &e))?;
        let store = Self {
            conn: Mutex::new(conn),
            read_only: false,
        };
        store.apply_schema()?;
        Ok(store)
    }

    /// 建表 + 迁移到 [`SUPPORTED_USER_VERSION`]（§6.1）。
    ///
    /// TC-DB-003：库文件的 `user_version` 高于本版本支持值时**拒绝写入**并报 `db.version_newer`，
    /// 不降级、不改动文件（调用方据此降级为无缓存 / 只读提示）。
    /// TC-DB-002：`user_version` 低于支持值时走 [`Self::migrate`]（单事务、失败回滚）。
    pub fn apply_schema(&self) -> Result<(), CoreError> {
        self.ensure_version_supported()?;
        self.apply_journal()?;
        {
            let conn = self.lock_conn()?;
            conn.pragma_update(None, "busy_timeout", 5_000)
                .map_err(|e| db_error("pragma_busy_timeout", "busy_timeout", &e))?;
        }
        self.migrate()?;
        Ok(())
    }

    /// 版本守卫（TC-DB-003）：`user_version` 高于支持值时在读后立即返回，不写任何 PRAGMA/DDL。
    fn ensure_version_supported(&self) -> Result<(), CoreError> {
        let conn = self.lock_conn()?;
        let current: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|e| db_error("pragma_user_version", "user_version", &e))?;
        if current > SUPPORTED_USER_VERSION {
            return Err(CoreError::new(
                ErrorCode::new("db.version_newer", 0),
                "db_version_newer",
                "apps_cache",
                "hint.refresh_list",
                format!("数据库来自更新版本（user_version={current} > {SUPPORTED_USER_VERSION}）"),
            ));
        }
        Ok(())
    }
}
