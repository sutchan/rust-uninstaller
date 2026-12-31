// crates/uninstaller-core/src/provider/records.rs v0.1.0
//! Provider 侧记录类型（docs/ARCHITECTURE.md §7.1「provider 侧记录类型」）。
//!
//! core 自有、可序列化友好的纯数据类型；Windows 实现在 platform crate 填充，
//! 单测由 `FakePlatformProvider` 构造。

use std::path::PathBuf;

use crate::types::app::AppArch;
use crate::types::group::AppSource;

/// UTC 时间戳（Unix 毫秒，`0` 表示未知）。
pub type Timestamp = i64;

/// 平台能力探测结果（ADR-010：以探测为准，不得比较版本号字符串）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlatformCapabilities {
    /// 注册表卸载键可读（所有受支持系统均为真）。
    pub registry_uninstall: bool,
    /// MSI 产品枚举可用（`MsiEnumProductsW`）。
    pub msi: bool,
    /// Appx / Store 包能力可用（Win8+；Win7 为假）。
    pub store_apps: bool,
    /// `StartupApproved` 启停机制可用（Win8+；Win7 走 `ToolManaged`）。
    pub startup_approved: bool,
    /// ETW 现代提供者（`Microsoft-Windows-Kernel-File` / `-Kernel-Registry`）可用。
    pub etw_modern: bool,
    /// `NT Kernel Logger` 独占会话可用（Win7 退化路径）。
    pub nt_kernel_logger: bool,
    /// 任务计划 COM（`ITaskService`）可连接。
    pub task_scheduler: bool,
    /// Restart Manager 可用（占用检测优先路径）。
    pub restart_manager: bool,
    /// 嵌套 Job 可用（Win8+）。
    pub nested_job: bool,
    /// per-monitor DPI v2 可用（Win10+）。
    pub per_monitor_dpi: bool,
    /// 当前进程已提权。
    pub elevated: bool,
    /// 只读降级形态（asInvoker 便携版 / 策略禁止提权，D5）。
    pub read_only: bool,
}

/// 系统目录根（由 platform 探测注入，core 不读环境变量）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SystemPaths {
    /// `%WINDIR%`（如 `C:\Windows`）。
    pub windows_dir: PathBuf,
    /// `%ProgramFiles%`。
    pub program_files: PathBuf,
    /// `%ProgramFiles(x86)%`。
    pub program_files_x86: PathBuf,
    /// `%ProgramData%`。
    pub program_data: PathBuf,
    /// 系统盘根（如 `C:\`）。
    pub system_drive: PathBuf,
    /// `%APPDATA%`（安装模式配置根）。
    pub app_data: PathBuf,
    /// `%LOCALAPPDATA%`（安装模式数据根）。
    pub local_app_data: PathBuf,
}

/// 扫描数据源的原始记录（未去重、未归一化；由 `ScanService` 聚合为 `InstalledApp`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawAppRecord {
    /// 来源（种类 + 来源键 + 是否受限访问）；缺失时由扫描器补齐。
    pub source: Option<AppSource>,
    /// 显示名（注册表 `DisplayName` / MSI 产品名 / 包显示名）。
    pub display_name: String,
    /// 发布者原文。
    pub publisher: String,
    /// 显示版本原文。
    pub display_version: String,
    /// 安装目录原文。
    pub install_location: String,
    /// 卸载命令原文（永不进入导出）。
    pub uninstall_command: String,
    /// 静默卸载命令原文。
    pub quiet_uninstall_command: String,
    /// 修改命令原文。
    pub modify_command: String,
    /// MSI `ProductCode`（无则空串）。
    pub product_code: String,
    /// 安装日期原文（`YYYYMMDD`）。
    pub install_date: String,
    /// `EstimatedSize`（KB，缺失为 `None`）。
    pub estimated_size_kb: Option<u64>,
    /// `SystemComponent` 标记。
    pub system_component: bool,
    /// `NoRemove` 标记。
    pub no_remove: bool,
    /// `NoModify` 标记。
    pub no_modify: bool,
    /// 隐藏条目（`Hidden` / 无卸载命令等）。
    pub hidden: bool,
    /// 主页 URL。
    pub url_info_about: String,
    /// 更新信息 URL。
    pub url_update_info: String,
    /// 帮助 URL。
    pub url_help: String,
    /// 架构（由视图推断：64 位视图 / `Wow6432Node` / 中性）。
    pub architecture: AppArch,
    /// 是否 Appx 包（`group == Store` 的判据）。
    pub is_appx: bool,
}

/// Store 包扫描结果：降级信息放在结果字段中（不返回假成功空列表）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreScanOutcome {
    /// 已枚举到的包记录。
    pub records: Vec<RawAppRecord>,
    /// 系统不支持 Store 能力（Win7 → `scan.store_unsupported`）。
    pub unsupported: bool,
    /// 其他降级原因（超时/解析失败/访问被拒）。
    pub degraded: Option<String>,
}

/// 图标提取规格。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconSpec {
    /// 图标源类型（`exe` / `ico` / `dll` / `package`）。
    pub source_type: String,
    /// 图标源路径（exe/ico/dll 或包标识）。
    pub source_path: String,
    /// 资源索引（0 为第一个图标）。
    pub index: i32,
    /// 目标边长（像素，如 32）。
    pub size: u32,
}

/// 提取到的图标位图（RGBA8，未压缩）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconData {
    /// 缓存键（`sha256:<hex16>:<size>`，见 `search::dedup::icon_cache_key`）。
    pub cache_key: String,
    /// 宽度（像素）。
    pub width: u32,
    /// 高度（像素）。
    pub height: u32,
    /// RGBA8 像素（长度 = `width * height * 4`）。
    pub rgba: Vec<u8>,
}

/// 进程快照条目。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessInfo {
    /// 进程 ID。
    pub pid: u32,
    /// 映像名（如 `setup.exe`）。
    pub name: String,
    /// 映像完整路径（权限不足时为 `None`）。
    pub image_path: Option<PathBuf>,
    /// 会话 ID。
    pub session_id: Option<u32>,
}

/// 文件占用信息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockInfo {
    /// 被占用的路径。
    pub path: PathBuf,
    /// 占用进程 PID 列表（Restart Manager 结果）。
    pub pids: Vec<u32>,
    /// 占用应用名列表（Restart Manager `RM_PROCESS_INFO.strAppName`）。
    pub apps: Vec<String>,
}
