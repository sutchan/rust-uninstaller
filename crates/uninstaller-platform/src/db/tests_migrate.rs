// crates/uninstaller-platform/src/db/tests_migrate.rs v0.1.0
//! schema 迁移契约测试（TC-DB-002）：单事务升级、失败回滚与只读降级。

#![allow(clippy::unwrap_used)]

use super::tests_db::sample_app;
use super::SqliteStore;

/// 造一个 schema v1 库（可选地放一个与 v2 索引同名的视图，让 v2 步骤必失败）。
fn make_v1(path: &std::path::Path, block_v2: bool) {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.execute_batch(super::schema::APPS_CACHE_DDL).unwrap();
    if block_v2 {
        conn.execute_batch("CREATE VIEW idx_apps_size AS SELECT 1 AS v;")
            .unwrap();
    }
    conn.pragma_update(None, "user_version", 1i64).unwrap();
}

fn temp_path(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("ru-mig-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("apps_cache.db");
    (dir, path)
}

#[test]
fn v1_database_is_migrated_to_supported_version() {
    let (dir, path) = temp_path("ok");
    make_v1(&path, false);
    let legacy = serde_json::to_string(&sample_app()).unwrap();
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute(
            "INSERT INTO apps_cache (id, grp, display_name, display_name_norm, scanned_at,
             source_fingerprint, payload_json) VALUES ('keep', 'apps', 'Kept', 'kept', 1, 'fp', ?1)",
            [legacy],
        )
        .unwrap();
    }

    let store = SqliteStore::open(&path).expect("v1 库应可迁移");
    assert_eq!(store.user_version().unwrap(), super::SUPPORTED_USER_VERSION);
    assert!(store.has_index("idx_apps_size").unwrap(), "v2 索引应已建");
    assert_eq!(store.load_apps().unwrap().len(), 1, "迁移后原有行必须保留");
    drop(store);

    // 再次打开版本不回退（迁移幂等）。
    let again = SqliteStore::open(&path).expect("已迁移库应可打开");
    assert_eq!(again.user_version().unwrap(), super::SUPPORTED_USER_VERSION);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn failed_migration_rolls_back_and_degrades_to_read_only() {
    let (dir, path) = temp_path("bad");
    make_v1(&path, true);

    let error = SqliteStore::open_or_recover(&path)
        .err()
        .expect("迁移失败必须上抛");
    assert_eq!(error.code().stable, "db.migration_failed");
    assert!(
        !std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().contains(".corrupt.")),
        "迁移失败不得隔离库文件"
    );
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 1, "失败必须回滚，版本号不升");
        conn.execute_batch("DROP VIEW idx_apps_size").unwrap();
    }

    let store = SqliteStore::open_read_only(&path).expect("只读降级可打开");
    assert!(store.is_read_only());
    assert!(
        store.upsert_apps(&[sample_app()], "fp").is_ok(),
        "只读下写被跳过"
    );
    drop(store);
    assert!(
        std::fs::metadata(&path).unwrap().len() > 0,
        "库文件保持原样"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn disk_cache_after_failed_migration_is_recovered_on_next_open() {
    let (dir, path) = temp_path("fix");
    make_v1(&path, true);
    assert!(SqliteStore::open(&path).is_err());
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch("DROP VIEW idx_apps_size").unwrap();
    }
    let store = SqliteStore::open(&path).expect("障碍移除后应迁移成功");
    assert!(!store.is_read_only());
    assert_eq!(store.user_version().unwrap(), super::SUPPORTED_USER_VERSION);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}
