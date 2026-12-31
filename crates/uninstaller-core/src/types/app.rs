// crates/uninstaller-core/src/types/app.rs v0.1.0
//! `InstalledApp`：列表条目（去重合并后的应用，docs/DATA-MODEL.md §2.2）。

use serde::{Deserialize, Serialize};

use super::group::{AppGroup, AppSource};

/// 大小不可用原因（`size_bytes == None` 时必有）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeUnavailable {
    /// 安装目录不存在。
    PathMissing,
    /// 目录不可读（权限受限）。
    AccessDenied,
    /// 安装位置不是目录。
    NotADirectory,
    /// 达到目录遍历上限（深度/条目数/时间预算）。
    EnumerationLimit,
}

/// 应用架构（Appx 可取；注册表来源多为 `None`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppArch {
    /// 32 位 x86。
    X86,
    /// 64 位 x64。
    X64,
    /// ARM64。
    Arm64,
    /// 架构无关（AnyCPU/neutral）。
    Neutral,
}

/// 去重合并后的应用条目。字段顺序即 JSON 序列化顺序（`docs/DATA-MODEL.md` §2.2）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstalledApp {
    /// `AppId`：由 `DedupKey` 确定性生成（`docs/DATA-MODEL.md` §3.1 第 5 条）。
    pub id: String,
    /// 所属分组。
    pub group: AppGroup,
    /// 原始显示名（不归一化）。
    pub display_name: String,
    /// `normalize_name(display_name)`，搜索/去重/排序用。
    pub display_name_norm: String,
    /// 显示版本（原始字符串）。
    pub display_version: Option<String>,
    /// 发布者原始字符串。
    pub publisher: Option<String>,
    /// `normalize_name(publisher)`；缺失为 `None`。
    pub publisher_norm: Option<String>,
    /// 安装日期（UTC Unix 秒，由 `InstallDate` 解析）。
    pub install_date: Option<i64>,
    /// 更新日期（UTC Unix 秒，由来源键最后写入时间等推算）。
    pub update_date: Option<i64>,
    /// 大小（字节）；未知为 `None`。
    pub size_bytes: Option<u64>,
    /// `true` = 目录递归求和/启发式估算；`false` = 注册表 `EstimatedSize`。
    pub size_is_estimated: bool,
    /// 大小不可用原因（与 `size_bytes` 互斥）。
    pub size_unavailable_reason: Option<SizeUnavailable>,
    /// 已规范化安装路径。
    pub install_location: Option<String>,
    /// 卸载命令（仅内部使用，绝不进入导出）。
    pub uninstall_command: Option<String>,
    /// 静默卸载命令。
    pub quiet_uninstall_command: Option<String>,
    /// 脱敏后的卸载命令摘要（仅显示/日志）。
    pub uninstall_command_sanitized: Option<String>,
    /// `ModifyPath`（如有）。
    pub modify_command: Option<String>,
    /// MSI ProductCode（`{GUID}`）或 Appx PackageFamilyName。
    pub product_code: Option<String>,
    /// 图标缓存键（`sha256:<hex 前 16 位>:<size>`）。
    pub icon_cache_key: Option<String>,
    /// 是否已有可用图标。
    pub has_icon: bool,
    /// `SystemComponent=1`。
    pub system_component: bool,
    /// `NoRemove=1`。
    pub no_remove: bool,
    /// `NoModify=1`。
    pub no_modify: bool,
    /// Hidden 分组判定结果（`docs/DATA-MODEL.md` §3.2）。
    pub hidden: bool,
    /// 存在 Install Tracker 记录（FR-10）。
    pub traced: bool,
    /// 安装日期在最近 `recent_install_days` 天内（FR-01 规则 6）。
    pub recent_install: bool,
    /// 仅允许强制卸载（如 Microsoft Edge）。
    pub forced_only: bool,
    /// 读取被权限拒绝（FR-01 异常分支）。
    pub limited_access: bool,
    /// 主卸载键（Ctrl+R 跳转目标）。
    pub registry_key_path: Option<String>,
    /// 安装目录当前是否存在。
    pub install_location_exists: bool,
    /// `URLInfoAbout`。
    pub homepage_url: Option<String>,
    /// `URLInfoHelp` / `URLUpdateInfo`。
    pub help_url: Option<String>,
    /// 来源集合（至少 1 条；多来源保留标签）。
    pub sources: Vec<AppSource>,
    /// 去重键聚合的来源键（与 `sources[].source_key` 对齐）。
    pub source_keys: Vec<String>,
    /// 是否 Appx/MSIX 包（`group == Store` 当且仅当此字段为 `true`）。
    pub is_appx: bool,
    /// 应用架构。
    pub architecture: Option<AppArch>,
    /// 本条记录扫描时间（UTC Unix 秒）。
    pub scanned_at: i64,
}
