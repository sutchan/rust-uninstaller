// crates/uninstaller-app/src/state/db_actor_tests.rs v0.1.0
//! `DbHandle` 的 actor 往返与降级测试（TC-DB-001 边角）。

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
