// crates/uninstaller-platform/src/db/schema.rs v0.1.0
//! `apps_cache` 表 DDL 与 UPSERT 语句（docs/DATA-MODEL.md §6.1、B-04）。

/// `apps_cache` 建表与索引（含 `source_fingerprint TEXT NOT NULL`）。
pub const APPS_CACHE_DDL: &str = r"
CREATE TABLE IF NOT EXISTS apps_cache (
  id                TEXT PRIMARY KEY,
  grp               TEXT NOT NULL,
  display_name      TEXT NOT NULL,
  display_name_norm TEXT NOT NULL,
  publisher_norm    TEXT,
  display_version   TEXT,
  size_bytes        INTEGER,
  size_is_estimated INTEGER NOT NULL DEFAULT 0,
  install_date      INTEGER,
  install_location  TEXT,
  traced            INTEGER NOT NULL DEFAULT 0,
  recent_install    INTEGER NOT NULL DEFAULT 0,
  system_component  INTEGER NOT NULL DEFAULT 0,
  hidden            INTEGER NOT NULL DEFAULT 0,
  limited_access    INTEGER NOT NULL DEFAULT 0,
  icon_cache_key    TEXT,
  scanned_at        INTEGER NOT NULL,
  source_fingerprint TEXT NOT NULL,
  payload_json      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_apps_group        ON apps_cache(grp, display_name_norm);
CREATE INDEX IF NOT EXISTS idx_apps_traced       ON apps_cache(traced) WHERE traced = 1;
CREATE INDEX IF NOT EXISTS idx_apps_scanned      ON apps_cache(scanned_at);
CREATE INDEX IF NOT EXISTS idx_apps_source_fp    ON apps_cache(source_fingerprint);
";

/// 迁移 v1 → v2：磁盘占用排序索引（`apps_cache` 按大小排序时常走它，TC-DB-002 的升级路径）。
pub const MIGRATE_V2_SIZE_INDEX: &str = r"
CREATE INDEX IF NOT EXISTS idx_apps_size ON apps_cache(size_bytes DESC);
";

/// 覆盖式 UPSERT（避免 DELETE+INSERT 的读空窗，B-04）。
pub const UPSERT_APP: &str = r"
INSERT INTO apps_cache (
  id, grp, display_name, display_name_norm, publisher_norm, display_version,
  size_bytes, size_is_estimated, install_date, install_location, traced,
  recent_install, system_component, hidden, limited_access, icon_cache_key,
  scanned_at, source_fingerprint, payload_json
) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)
ON CONFLICT(id) DO UPDATE SET
  grp = excluded.grp,
  display_name = excluded.display_name,
  display_name_norm = excluded.display_name_norm,
  publisher_norm = excluded.publisher_norm,
  display_version = excluded.display_version,
  size_bytes = excluded.size_bytes,
  size_is_estimated = excluded.size_is_estimated,
  install_date = excluded.install_date,
  install_location = excluded.install_location,
  traced = excluded.traced,
  recent_install = excluded.recent_install,
  system_component = excluded.system_component,
  hidden = excluded.hidden,
  limited_access = excluded.limited_access,
  icon_cache_key = excluded.icon_cache_key,
  scanned_at = excluded.scanned_at,
  source_fingerprint = excluded.source_fingerprint,
  payload_json = excluded.payload_json
";

/// 冷启动首屏读取（按分组与名称排序；`scanned_at` 取列值，列为唯一权威）。
pub const SELECT_APPS: &str =
    "SELECT payload_json, scanned_at FROM apps_cache ORDER BY grp, display_name_norm, id";

/// 读取已有缓存的来源指纹。
pub const SELECT_FINGERPRINT: &str = "SELECT source_fingerprint FROM apps_cache LIMIT 1";
