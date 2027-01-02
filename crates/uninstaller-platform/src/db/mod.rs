// crates/uninstaller-platform/src/db/mod.rs v0.1.0
//! `DbSink` 的 SQLite 端实现（docs/DATA-MODEL.md §6.1、B-04）。
//!
//! core 不依赖 `rusqlite`；本模块独占 `rusqlite::Connection`，实现 `apps_cache`
//! 的幂等 UPSERT（`ON CONFLICT(id) DO UPDATE`）与 `source_fingerprint TEXT NOT NULL`。

pub mod error;
pub mod schema;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use uninstaller_core::db::{DbReply, DbRequest, DbSink, ReplySender};
use uninstaller_core::errors::{CoreError, ErrorCode};
use uninstaller_core::types::app::InstalledApp;

use self::error::{db_error, db_error_of, group_name};

/// 本版本支持的 `apps_cache` schema 版本（`PRAGMA user_version`）。
pub const SUPPORTED_USER_VERSION: i64 = 1;

/// SQLite 缓存存储（实现 core 的 `DbSink`）。
pub struct SqliteStore {
    conn: Mutex<Connection>,
}

impl SqliteStore {
    /// 打开（或创建）数据库文件并应用 schema v1。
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
                // TC-DB-003：来自更新版本的库绝不隔离重建，否则会毁掉用户的未来数据。
                if first.code().stable == "db.version_newer" {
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

    /// 内存数据库（用于契约测试与无盘降级）。
    pub fn open_in_memory() -> Result<Self, CoreError> {
        let conn =
            Connection::open_in_memory().map_err(|e| db_error("open_in_memory", ":memory:", &e))?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.apply_schema()?;
        Ok(store)
    }

    /// 幂等建表与 `PRAGMA user_version = 1`（§6.1）。
    ///
    /// TC-DB-003：库文件的 `user_version` 高于本版本支持值（1）时**拒绝写入**并报 `db.version_newer`，
    /// 不降级、不改动文件（调用方据此降级为无缓存 / 只读提示）。
    pub fn apply_schema(&self) -> Result<(), CoreError> {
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
        let _ = conn
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| db_error("pragma_journal", "journal_mode", &e))?;
        conn.pragma_update(None, "busy_timeout", 5_000)
            .map_err(|e| db_error("pragma_busy_timeout", "busy_timeout", &e))?;
        conn.execute_batch(schema::APPS_CACHE_DDL)
            .map_err(|e| db_error("migrate", "apps_cache", &e))?;
        conn.pragma_update(None, "user_version", 1)
            .map_err(|e| db_error("migrate", "user_version", &e))?;
        Ok(())
    }

    /// 覆盖式 UPSERT 应用缓存（`ON CONFLICT(id) DO UPDATE`，附来源指纹）。
    pub fn upsert_apps(
        &self,
        apps: &[InstalledApp],
        source_fingerprint: &str,
    ) -> Result<(), CoreError> {
        let mut conn = self.lock_conn()?;
        let tx = conn
            .transaction()
            .map_err(|e| db_error("begin_transaction", "apps_cache", &e))?;
        for app in apps {
            let payload =
                serde_json::to_string(app).map_err(|e| db_error_of("serialize", &app.id, &e))?;
            tx.execute(
                schema::UPSERT_APP,
                rusqlite::params![
                    app.id,
                    group_name(app.group),
                    app.display_name,
                    app.display_name_norm,
                    app.publisher_norm,
                    app.display_version,
                    app.size_bytes.map(|v| v as i64),
                    i64::from(app.size_is_estimated),
                    app.install_date,
                    app.install_location,
                    i64::from(app.traced),
                    i64::from(app.recent_install),
                    i64::from(app.system_component),
                    i64::from(app.hidden),
                    i64::from(app.limited_access),
                    app.icon_cache_key,
                    app.scanned_at,
                    source_fingerprint,
                    payload,
                ],
            )
            .map_err(|e| db_error("upsert_app", &app.id, &e))?;
        }
        tx.commit()
            .map_err(|e| db_error("commit", "apps_cache", &e))?;
        Ok(())
    }

    /// 读取应用缓存（冷启动首屏）。
    pub fn load_apps(&self) -> Result<Vec<InstalledApp>, CoreError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn
            .prepare(schema::SELECT_APPS)
            .map_err(|e| db_error("prepare", "apps_cache", &e))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(|e| db_error("query", "apps_cache", &e))?;
        let mut apps = Vec::new();
        for row in rows {
            let (json, scanned_at) = row.map_err(|e| db_error("row", "apps_cache", &e))?;
            let mut app: InstalledApp = serde_json::from_str(&json)
                .map_err(|e| db_error_of("deserialize", "apps_cache", &e))?;
            // 以 `scanned_at` 列为权威（有索引、可被 TTL 查询命中），覆盖 payload 内的副本。
            app.scanned_at = scanned_at;
            apps.push(app);
        }
        Ok(apps)
    }

    /// 读取当前缓存的来源指纹（无缓存时为空串）。
    pub fn current_fingerprint(&self) -> Result<String, CoreError> {
        let conn = self.lock_conn()?;
        conn.query_row(schema::SELECT_FINGERPRINT, [], |row| {
            row.get::<_, String>(0)
        })
        .optional()
        .map(|v| v.unwrap_or_default())
        .map_err(|e| db_error("query_fingerprint", "apps_cache", &e))
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>, CoreError> {
        self.conn.lock().map_err(|_| {
            CoreError::new(
                ErrorCode::new("op.error", 0),
                "db_lock",
                "apps_cache",
                "hint.refresh_list",
                "数据库连接锁已中毒",
            )
        })
    }
}

/// 把损坏的缓存文件改名隔离（连同 `-wal`/`-shm` 伴生文件），返回备份路径。
fn quarantine(path: &Path) -> Result<PathBuf, CoreError> {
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

impl DbSink for SqliteStore {
    fn enqueue(&self, req: DbRequest) -> Result<(), CoreError> {
        // 先克隆回执通道，保证失败时也能回传 DbReply::Failed
        let reply: Option<ReplySender> = match &req {
            DbRequest::UpsertApps { reply, .. } | DbRequest::Flush { reply } => reply.clone(),
            DbRequest::LoadApps { reply } => Some(reply.clone()),
        };
        let result = match req {
            DbRequest::UpsertApps {
                apps,
                source_fingerprint,
                ..
            } => self
                .upsert_apps(&apps, &source_fingerprint)
                .map(|()| send_reply(&reply, DbReply::Done)),
            DbRequest::LoadApps { .. } => self
                .load_apps()
                .map(|apps| send_reply(&reply, DbReply::Apps(apps))),
            DbRequest::Flush { .. } => {
                send_reply(&reply, DbReply::Done);
                Ok(())
            }
        };
        if let Err(err) = &result {
            send_reply(&reply, DbReply::Failed(err.clone()));
        }
        result
    }

    fn flush(&self) -> Result<(), CoreError> {
        Ok(())
    }
}

fn send_reply(reply: &Option<ReplySender>, msg: DbReply) {
    if let Some(tx) = reply {
        let _ = tx.send(msg);
    }
}
