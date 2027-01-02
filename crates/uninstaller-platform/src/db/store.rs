// crates/uninstaller-platform/src/db/store.rs v0.1.0
//! 缓存读写（UPSERT / 冷启动读取 / 来源指纹）与连接锁。

use std::sync::MutexGuard;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension};
use uninstaller_core::errors::{CoreError, ErrorCode};
use uninstaller_core::types::app::InstalledApp;

use super::error::{db_error, db_error_of, group_name};
use super::schema;
use super::SqliteStore;

/// `SQLITE_BUSY` 的退避间隔（毫秒，TC-DB-006：50/100/200 三次）。
pub const BUSY_RETRY_DELAYS_MS: [u64; 3] = [50, 100, 200];

impl SqliteStore {
    /// 覆盖式 UPSERT 应用缓存（`ON CONFLICT(id) DO UPDATE`，附来源指纹）。
    ///
    /// TC-DB-006：遇 `SQLITE_BUSY` 按 50/100/200ms 退避重试 3 次，最终仍失败则返回
    /// 稳定码 `db.busy`（调用方据此提示「另一个实例正在写入」而非崩溃）。
    /// TC-DB-002：只读降级时跳过写入（缓存不更新，扫描与界面照常）。
    pub fn upsert_apps(
        &self,
        apps: &[InstalledApp],
        source_fingerprint: &str,
    ) -> Result<(), CoreError> {
        if self.read_only {
            tracing::info!(
                code = "db.read_only_skip",
                count = apps.len(),
                "缓存处于只读降级，跳过写回"
            );
            return Ok(());
        }
        with_busy_retry(|| self.upsert_once(apps, source_fingerprint))
    }

    /// 调整 `busy_timeout`（毫秒；测试与便携场景可缩短以快速暴露 BUSY）。
    pub fn set_busy_timeout(&self, ms: u32) -> Result<(), CoreError> {
        let conn = self.lock_conn()?;
        conn.pragma_update(None, "busy_timeout", ms)
            .map_err(|e| db_error("pragma_busy_timeout", "busy_timeout", &e))
    }

    fn upsert_once(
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

    /// 当前 `PRAGMA user_version`（迁移自检用）。
    pub fn user_version(&self) -> Result<i64, CoreError> {
        let conn = self.lock_conn()?;
        conn.pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|e| db_error("pragma_user_version", "user_version", &e))
    }

    /// 指定名字的索引是否存在（迁移自检用）。
    pub fn has_index(&self, name: &str) -> Result<bool, CoreError> {
        let conn = self.lock_conn()?;
        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'index' AND name = ?1",
                [name],
                |row| row.get(0),
            )
            .map_err(|e| db_error("query_index", name, &e))?;
        Ok(count > 0)
    }

    /// 取连接锁（中毒视为错误，不 panic）。
    pub(super) fn lock_conn(&self) -> Result<MutexGuard<'_, Connection>, CoreError> {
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

/// `db.busy` 退避重试（TC-DB-006）；其它错误直接上抛。
fn with_busy_retry<T>(mut op: impl FnMut() -> Result<T, CoreError>) -> Result<T, CoreError> {
    let mut attempt = 0usize;
    loop {
        match op() {
            Ok(value) => return Ok(value),
            Err(error) => {
                let busy = error.code().stable == "db.busy";
                if !busy || attempt >= BUSY_RETRY_DELAYS_MS.len() {
                    return Err(error);
                }
                std::thread::sleep(Duration::from_millis(BUSY_RETRY_DELAYS_MS[attempt]));
                attempt += 1;
            }
        }
    }
}
