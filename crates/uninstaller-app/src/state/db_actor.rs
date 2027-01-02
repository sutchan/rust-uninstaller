// crates/uninstaller-app/src/state/db_actor.rs v0.1.0
//! 存储 actor（T10 余项 / B-04 运行侧）：`DbSink` 的 app 侧实现。
//!
//! 职责边界：独占 `rusqlite::Connection` 的后台线程 + 与 UI 握手的两件事
//! ——启动时读缓存（冷启动首屏，TC-PERF-001）与扫描后写回缓存。
//! `cache` feature 关闭时退化为空实现：不打开数据库、不产生任何 IO。

/// 读缓存的最长等待（只等回执、不参与扫描；首屏总预算见 `docs/QA-PLAN.md` §6.18）。
#[cfg(feature = "cache")]
pub const CACHE_REPLY_TIMEOUT_MS: u64 = 300;

/// 打开缓存库时值得告知用户的降级原因（`cache` 开关两侧都存在的类型，避免调用方分叉）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbNote {
    /// 库文件来自更新版本（`user_version` 高于支持值），已停用缓存且未改动文件（TC-DB-003）。
    #[cfg_attr(not(feature = "cache"), allow(dead_code))]
    VersionNewer,
}

#[cfg(feature = "cache")]
mod imp {
    use std::path::Path;
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::thread;
    use std::time::Duration;

    use uninstaller_core::db::{DbReply, DbRequest, DbSink};
    use uninstaller_core::scan::source_fingerprint;
    use uninstaller_core::types::app::InstalledApp;
    use uninstaller_platform::db::SqliteStore;

    use super::CACHE_REPLY_TIMEOUT_MS;

    pub use super::DbNote;

    /// 缓存 actor 句柄（句柄可跨线程使用，连接只在 actor 线程内）。
    pub struct DbHandle {
        tx: Sender<DbRequest>,
    }

    impl DbHandle {
        /// 同 [`Self::spawn`]，并回传需要提示给用户的降级原因（TC-DB-003）。
        ///
        /// 文件损坏时走 `open_or_recover`：先把损坏文件隔离成 `*.corrupt.<ts>` 再重建（TC-DB-001）；
        /// 「来自更新版本」不隔离、不改写，只降级并回 `DbNote::VersionNewer`。
        pub fn spawn_with_note(path: &Path) -> (Option<Self>, Option<DbNote>) {
            let store = match SqliteStore::open_or_recover(path) {
                Ok((store, backup)) => {
                    if let Some(backup) = backup {
                        tracing::warn!(backup = %backup.display(), "apps_cache 损坏，已隔离并重建");
                    }
                    store
                }
                Err(error) => {
                    tracing::warn!(error = %error, "apps_cache 不可用，缓存降级关闭");
                    let note =
                        (error.code().stable == "db.version_newer").then_some(DbNote::VersionNewer);
                    return (None, note);
                }
            };
            let (tx, rx): (Sender<DbRequest>, Receiver<DbRequest>) = channel();
            let spawned = thread::Builder::new()
                .name("ru-db".to_string())
                .spawn(move || {
                    while let Ok(req) = rx.recv() {
                        if let Err(error) = store.enqueue(req) {
                            tracing::warn!(error = %error, "apps_cache 请求失败");
                        }
                    }
                })
                .is_ok();
            if !spawned {
                return (None, None);
            }
            (Some(Self { tx }), None)
        }

        /// 读缓存条目（超时、空库或失败都返回 `None`，调用方随后走全量扫描）。
        pub fn load_cached(&self) -> Option<Vec<InstalledApp>> {
            let (reply, rx) = channel();
            self.tx.send(DbRequest::LoadApps { reply }).ok()?;
            match rx.recv_timeout(Duration::from_millis(CACHE_REPLY_TIMEOUT_MS)) {
                Ok(DbReply::Apps(apps)) if !apps.is_empty() => Some(apps),
                Ok(DbReply::Failed(error)) => {
                    tracing::warn!(error = %error, "apps_cache 读取失败，走全量枚举");
                    None
                }
                _ => None,
            }
        }

        /// 覆盖式写回扫描结果（指纹取条目集合的 `sha256` 前 16 位，见 core `source_fingerprint`）。
        pub fn upsert(&self, apps: &[InstalledApp]) {
            let fingerprint = source_fingerprint(apps);
            let req = DbRequest::UpsertApps {
                apps: apps.to_vec(),
                source_fingerprint: fingerprint,
                reply: None,
            };
            if let Err(error) = self.tx.send(req) {
                tracing::warn!(error = %error, "apps_cache 写入请求未送达");
            }
        }
    }
}

#[cfg(feature = "cache")]
pub use imp::DbHandle;

#[cfg(not(feature = "cache"))]
mod imp_off {
    use uninstaller_core::types::app::InstalledApp;

    use super::DbNote;

    /// 未启用 `cache` feature 时的空句柄：不打开数据库，读缓存恒为空。
    #[derive(Clone, Copy, Debug, Default)]
    pub struct DbHandle;

    impl DbHandle {
        /// 始终 `(None, None)`：无缓存也就没有降级提示。
        pub fn spawn_with_note(_path: &std::path::Path) -> (Option<Self>, Option<DbNote>) {
            (None, None)
        }

        /// 始终返回 `None`（无缓存）。
        pub fn load_cached(&self) -> Option<Vec<InstalledApp>> {
            None
        }

        /// 空实现。
        pub fn upsert(&self, _apps: &[InstalledApp]) {}
    }
}

#[cfg(not(feature = "cache"))]
pub use imp_off::DbHandle;

#[cfg(all(test, feature = "cache"))]
mod tests {
    use uninstaller_core::db::{DbRequest, DbSink};
    use uninstaller_core::types::app::InstalledApp;

    use super::DbHandle;

    fn sample_app() -> InstalledApp {
        crate::test_fixture::sample_apps()
            .into_iter()
            .next()
            .expect("夹具至少 1 条")
    }

    /// 句柄 → actor 线程 → SQLite 的往返：写入后能读回同一条目。
    #[test]
    fn upsert_then_load_returns_cached_apps() {
        let dir = std::env::temp_dir().join(format!("ru-db-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("临时目录可建");
        let handle = DbHandle::spawn_with_note(&dir.join("apps_cache.db"))
            .0
            .expect("临时库可打开");

        assert!(handle.load_cached().is_none(), "空库不应有缓存");
        let app = sample_app();
        handle.upsert(std::slice::from_ref(&app));

        let mut cached = None;
        for _ in 0..50 {
            if let Some(apps) = handle.load_cached() {
                cached = Some(apps);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let cached = cached.expect("写回后应能读到缓存");
        assert_eq!(cached.len(), 1);
        assert_eq!(cached[0].id, app.id);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 数据库不可建时降级为 `None`，`NullDbSink` 仍可接受请求。
    #[test]
    fn missing_database_degrades_to_no_cache() {
        let path = std::env::temp_dir()
            .join("ru-db-missing")
            .join("no-such-dir")
            .join("x.db");
        assert!(
            DbHandle::spawn_with_note(&path).0.is_none(),
            "父目录不存在时应降级"
        );
        assert!(uninstaller_core::db::NullDbSink
            .enqueue(DbRequest::Flush { reply: None })
            .is_ok());
    }
}
