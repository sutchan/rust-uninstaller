// crates/uninstaller-platform/src/db/tests_db.rs v0.1.0
//! `apps_cache` 的 SQLite 端契约测试（腐蚀恢复、版本守卫、BUSY 退避、日志模式）。

#![allow(clippy::unwrap_used)]

use uninstaller_core::db::{DbReply, DbRequest, DbSink};
use uninstaller_core::scan::source_fingerprint;
use uninstaller_core::types::app::{AppArch, InstalledApp};
use uninstaller_core::types::group::{AppGroup, AppSource, AppSourceKind};

use super::SqliteStore;

pub(super) fn sample_app() -> InstalledApp {
    InstalledApp {
        id: "11111111-1111-4111-8111-111111111111".to_string(),
        group: AppGroup::Apps,
        display_name: "Contract Sample".to_string(),
        display_name_norm: "contract sample".to_string(),
        display_version: Some("1.0".to_string()),
        publisher: Some("Contoso".to_string()),
        publisher_norm: Some("contoso".to_string()),
        install_date: None,
        update_date: None,
        size_bytes: Some(1024),
        size_is_estimated: false,
        size_unavailable_reason: None,
        install_location: None,
        uninstall_command: None,
        quiet_uninstall_command: None,
        uninstall_command_sanitized: None,
        modify_command: None,
        product_code: None,
        icon_cache_key: None,
        has_icon: false,
        system_component: false,
        no_remove: false,
        no_modify: false,
        hidden: false,
        traced: false,
        recent_install: false,
        forced_only: false,
        limited_access: false,
        registry_key_path: None,
        install_location_exists: false,
        homepage_url: None,
        help_url: None,
        sources: vec![AppSource::new(
            AppSourceKind::RegistryUninstall64,
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{A}",
            false,
        )],
        source_keys: vec![
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{A}".to_string(),
        ],
        is_appx: false,
        architecture: Some(AppArch::X64),
        scanned_at: 0,
    }
}

#[test]
fn corrupt_cache_file_is_quarantined_and_rebuilt() {
    let dir = std::env::temp_dir().join(format!("ru-corrupt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("apps_cache.db");
    std::fs::write(&path, b"not a sqlite database at all").unwrap();

    let (store, backup) = SqliteStore::open_or_recover(&path).expect("损坏后可重建");
    let backup = backup.expect("应隔离损坏文件");
    assert_eq!(
        std::fs::read(&backup).unwrap(),
        b"not a sqlite database at all",
        "备份保留原始字节"
    );
    assert!(path.is_file(), "原路径已是新建的库");
    assert!(store.load_apps().unwrap().is_empty());
    assert!(store.current_fingerprint().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn newer_schema_version_is_refused_and_file_left_intact() {
    // TC-DB-003：user_version 高于支持值 → 拒绝写入、不隔离不改写。
    let dir = std::env::temp_dir().join(format!("ru-newer-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("apps_cache.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.pragma_update(None, "user_version", 99).unwrap();
    }
    let before = std::fs::read(&path).unwrap();

    let error = SqliteStore::open_or_recover(&path)
        .err()
        .expect("更高版本必须拒绝");
    assert_eq!(error.code().stable, "db.version_newer");
    assert_eq!(std::fs::read(&path).unwrap(), before, "不得改写或隔离文件");
    assert!(
        !std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|entry| entry.file_name().to_string_lossy().contains(".corrupt.")),
        "更高版本的库不得被隔离"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn apps_cache_ddl_has_source_fingerprint_and_upsert_is_idempotent() {
    let store = SqliteStore::open_in_memory().unwrap();
    let app = sample_app();
    let fp = source_fingerprint(&[app.clone()]);
    let app = InstalledApp {
        scanned_at: 1_798_700_000,
        ..app
    };
    store.upsert_apps(&[app.clone()], &fp).unwrap();
    store.upsert_apps(&[app.clone()], &fp).unwrap();
    assert_eq!(store.load_apps().unwrap().len(), 1);
    // `scanned_at` 以列为权威（TTL 判据依赖它，不受 payload 副本影响）。
    assert_eq!(store.load_apps().unwrap()[0].scanned_at, 1_798_700_000);
    assert_eq!(store.current_fingerprint().unwrap(), fp);

    let (tx, rx) = std::sync::mpsc::channel::<DbReply>();
    store.enqueue(DbRequest::LoadApps { reply: tx }).unwrap();
    assert!(matches!(rx.recv().unwrap(), DbReply::Apps(v) if v.len() == 1));
    assert!(store.flush().is_ok());
}

#[test]
fn busy_write_retries_three_times_then_reports_db_busy() {
    let dir = std::env::temp_dir().join(format!("ru-busy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("apps_cache.db");
    let store = SqliteStore::open(&path).expect("磁盘库可打开");
    store.set_busy_timeout(10).expect("可缩短 busy_timeout");

    // 另一实例持有写锁（RESERVED），本连接的写入必得 SQLITE_BUSY。
    let other = rusqlite::Connection::open(&path).expect("另一实例可打开");
    other.execute_batch("BEGIN IMMEDIATE").expect("可取写锁");

    let app = sample_app();
    let started = std::time::Instant::now();
    let error = store
        .upsert_apps(std::slice::from_ref(&app), "fp")
        .expect_err("写锁被占时应报 db.busy");
    let waited = started.elapsed().as_millis();
    assert_eq!(error.code().stable, "db.busy", "应是稳定码而非崩溃");
    assert!(waited >= 350, "三次退避应 ≥350ms，实际 {waited}ms");

    other.execute_batch("ROLLBACK").expect("可释放写锁");
    drop(other);
    store
        .upsert_apps(&[app], "fp")
        .expect("写锁释放后应写入成功");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn journal_mode_is_wal_on_disk_and_falls_back_elsewhere() {
    // 磁盘库：WAL 可用（TC-DB-004 的正向分支）。
    let dir = std::env::temp_dir().join(format!("ru-journal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("apps_cache.db");
    let store = SqliteStore::open(&path).expect("磁盘库可打开");
    assert_eq!(store.journal_mode().unwrap().to_ascii_lowercase(), "wal");
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);

    // 内存库：`journal_mode=WAL` 返回 `memory`，`apply_journal` 必须回退 DELETE 且不报错。
    let memory = SqliteStore::open_in_memory().expect("内存库可打开");
    let mode = memory.journal_mode().unwrap().to_ascii_lowercase();
    assert!(
        mode == "memory" || mode == "delete",
        "内存库日志模式应为 memory/delete，实际 {mode}"
    );
}
