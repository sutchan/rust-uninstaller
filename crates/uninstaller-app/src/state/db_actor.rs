// crates/uninstaller-app/src/state/db_actor.rs v0.1.0
//! 存储 actor（T10 余项 / B-04 运行侧）：`DbSink` 的 app 侧实现。
//!
//! 职责边界：独占 `rusqlite::Connection` 的后台线程 + 与 UI 握手的两件事
//! ——启动时读缓存（冷启动首屏，TC-PERF-001）与扫描后写回缓存。
//! `cache` feature 关闭时退化为空实现：不打开数据库、不产生任何 IO。

/// 读缓存的最长等待（只等回执、不参与扫描；首屏总预算见 `docs/QA-PLAN.md` §6.18）。
#[cfg(feature = "cache")]
pub const CACHE_REPLY_TIMEOUT_MS: u64 = 300;

/// 打开缓存库或后台写回时值得告知用户的降级原因（`cache` 开关两侧都存在的类型，避免调用方分叉）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbNote {
    /// 库文件来自更新版本（`user_version` 高于支持值），已停用缓存且未改动文件（TC-DB-003）。
    #[cfg_attr(not(feature = "cache"), allow(dead_code))]
    VersionNewer,
    /// 写回遇 `SQLITE_BUSY` 退避重试仍失败：另一实例正在写入（TC-DB-006）。
    #[cfg_attr(not(feature = "cache"), allow(dead_code))]
    Busy,
    /// schema 迁移失败，缓存降级为只读（TC-DB-002）。
    #[cfg_attr(not(feature = "cache"), allow(dead_code))]
    MigrationFailed,
}

#[cfg(feature = "cache")]
mod imp {
    use std::path::Path;
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::{Arc, Mutex};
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
        /// actor 线程记录、UI 线程取走的降级提示（TC-DB-006）。
        note: Arc<Mutex<Option<DbNote>>>,
    }

    impl DbHandle {
        /// 同 [`Self::spawn`]，并回传需要提示给用户的降级原因（TC-DB-003 / TC-DB-002）。
        ///
        /// 文件损坏时走 `open_or_recover`：先把损坏文件隔离成 `*.corrupt.<ts>` 再重建（TC-DB-001）；
        /// 「来自更新版本」不隔离、不改写，只降级并回 `DbNote::VersionNewer`；
        /// 「迁移失败」回滚后以只读连接继续（缓存能读、不写），回 `DbNote::MigrationFailed`。
        pub fn spawn_with_note(path: &Path) -> (Option<Self>, Option<DbNote>) {
            let mut pending = None;
            let store = match SqliteStore::open_or_recover(path) {
                Ok((store, backup)) => {
                    if let Some(backup) = backup {
                        tracing::warn!(backup = %backup.display(), "apps_cache 损坏，已隔离并重建");
                    }
                    store
                }
                Err(error) => {
                    let code = error.code().stable;
                    if code != "db.migration_failed" {
                        tracing::warn!(error = %error, "apps_cache 不可用，缓存降级关闭");
                        let note = (code == "db.version_newer").then_some(DbNote::VersionNewer);
                        return (None, note);
                    }
                    tracing::warn!(error = %error, "apps_cache 迁移失败，降级为只读");
                    pending = Some(DbNote::MigrationFailed);
                    match SqliteStore::open_read_only(path) {
                        Ok(store) => store,
                        Err(error) => {
                            tracing::warn!(error = %error, "只读打开也失败，缓存关闭");
                            return (None, pending);
                        }
                    }
                }
            };
            let (tx, rx): (Sender<DbRequest>, Receiver<DbRequest>) = channel();
            let note = Arc::new(Mutex::new(None));
            let worker_note = Arc::clone(&note);
            let spawned = thread::Builder::new()
                .name("ru-db".to_string())
                .spawn(move || {
                    while let Ok(req) = rx.recv() {
                        if let Err(error) = store.enqueue(req) {
                            tracing::warn!(error = %error, "apps_cache 请求失败");
                            if error.code().stable == "db.busy" {
                                if let Ok(mut slot) = worker_note.lock() {
                                    *slot = Some(DbNote::Busy);
                                }
                            }
                        }
                    }
                })
                .is_ok();
            if !spawned {
                return (None, None);
            }
            (Some(Self { tx, note }), pending)
        }

        /// 取走待提示的降级原因（UI 每帧调用，取后清空）。
        pub fn take_note(&self) -> Option<DbNote> {
            self.note.lock().ok().and_then(|mut slot| slot.take())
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

        /// 无缓存也就没有降级提示。
        pub fn take_note(&self) -> Option<DbNote> {
            None
        }
    }
}

#[cfg(not(feature = "cache"))]
pub use imp_off::DbHandle;

#[cfg(all(test, feature = "cache"))]
#[path = "db_actor_tests.rs"]
mod tests;
