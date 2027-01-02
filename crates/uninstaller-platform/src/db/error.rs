// crates/uninstaller-platform/src/db/error.rs v0.1.0
//! SQLite 错误归一与分组枚举名映射（docs/ARCHITECTURE.md §15.6）。

use uninstaller_core::errors::{CoreError, ErrorCode};
use uninstaller_core::types::group::AppGroup;

/// 分组枚举 → `apps_cache.grp` 列值（`docs/DATA-MODEL.md` §2.1）。
#[must_use]
pub fn group_name(group: AppGroup) -> &'static str {
    match group {
        AppGroup::Apps => "apps",
        AppGroup::System => "system",
        AppGroup::Hidden => "hidden",
        AppGroup::Store => "store",
    }
}

/// `SQLITE_BUSY` / `SQLITE_LOCKED`：另一实例正持有写锁（TC-DB-006）。
#[must_use]
pub fn is_busy(err: &rusqlite::Error) -> bool {
    matches!(
        err,
        rusqlite::Error::SqliteFailure(e, _)
            if matches!(
                e.code,
                rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
            )
    )
}

/// 把 `rusqlite::Error` 转为带原始扩展码的 `CoreError`。
#[must_use]
pub fn db_error(op: &'static str, target: &str, err: &rusqlite::Error) -> CoreError {
    if is_busy(err) {
        return CoreError::new(
            ErrorCode::new("db.busy", 0x8000_0005),
            op,
            target,
            "hint.retry",
            format!("数据库被另一实例占用: {err}"),
        );
    }
    let raw = match err {
        rusqlite::Error::SqliteFailure(e, _) => e.extended_code.get().unsigned_abs(),
        _ => 0,
    };
    build(op, target, raw, format!("SQLite 操作失败: {err}"))
}

/// 非 SQLite 来源的错误（如 `serde_json`）归一为同一错误域（`raw` 记 0）。
#[must_use]
pub fn db_error_of(op: &'static str, target: &str, err: &dyn std::fmt::Display) -> CoreError {
    build(op, target, 0, format!("SQLite 载荷处理失败: {err}"))
}

fn build(op: &'static str, target: &str, raw: u32, message: String) -> CoreError {
    CoreError::new(
        ErrorCode::new("op.error", raw),
        op,
        target,
        "hint.refresh_list",
        message,
    )
}
