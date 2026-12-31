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

/// 把 `rusqlite::Error` 转为带原始扩展码的 `CoreError`。
#[must_use]
pub fn db_error(op: &'static str, target: &str, err: &rusqlite::Error) -> CoreError {
    let raw = match err {
        rusqlite::Error::SqliteFailure(e, _) => e.extended_code,
        _ => 0,
    };
    CoreError::new(
        ErrorCode::new("op.error", raw),
        op,
        target,
        "hint.refresh_list",
        format!("SQLite 操作失败: {err}"),
    )
}
