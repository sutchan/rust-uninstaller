// crates/uninstaller-platform/src/windows_impl.rs v0.1.0
//! Windows 平台提供者（`PlatformProvider` / `AppSourceProvider` / `IconProvider`）。
//!
//! 能力在构造时**逐项运行时探测**（ADR-010，不比较版本号字符串）；
//! 系统路径取自进程环境变量；数据根按运行形态解析（便携模式 `<exe_dir>\data`，
//! 安装模式 `%LOCALAPPDATA%\rust-uninstaller`，见 `paths` 与 `docs/ARCHITECTURE.md` §6.5）。

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use uninstaller_core::provider::records::{
    IconData, IconSpec, PlatformCapabilities, RawAppRecord, StoreScanOutcome, SystemPaths,
    Timestamp,
};
use uninstaller_core::provider::{AppSourceProvider, Clock, IconProvider, PlatformProvider};

use crate::{appx, capabilities, icons, registry};

/// 系统时钟：UTC 毫秒时间戳。
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_utc(&self) -> Timestamp {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| {
            Timestamp::try_from(d.as_millis()).unwrap_or(Timestamp::MAX)
        })
    }
}

/// Windows 平台提供者（顶层入口 + 应用数据源 + 图标）。
#[derive(Clone, Debug)]
pub struct WindowsProvider {
    clock: SystemClock,
    paths: SystemPaths,
    capabilities: PlatformCapabilities,
    data_root: PathBuf,
}

impl Default for WindowsProvider {
    fn default() -> Self {
        Self::new()
    }
}

/// 当前进程可执行文件所在目录（取不到时退回当前目录）。
fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

impl WindowsProvider {
    /// 探测能力并组装系统路径与数据根。
    #[must_use]
    pub fn new() -> Self {
        // `%SystemDrive%` 是 `C:` 形态（不是绝对路径），补上根分隔符后再用。
        let system_drive = drive_root(env_path("SystemDrive"));
        let windows_dir = env_path("WINDIR").unwrap_or_else(|| system_drive.join("Windows"));
        let program_files =
            env_path("ProgramFiles").unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
        let program_files_x86 = env_path("ProgramFiles(x86)")
            .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)"));
        let program_data =
            env_path("ProgramData").unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        let app_data = env_path("APPDATA")
            .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Roaming"));
        let local_app_data = env_path("LOCALAPPDATA")
            .unwrap_or_else(|| PathBuf::from(r"C:\Users\Default\AppData\Local"));
        let data_root = crate::paths::resolve_data_root(&exe_dir(), &local_app_data).path;
        Self {
            clock: SystemClock,
            paths: SystemPaths {
                windows_dir,
                program_files,
                program_files_x86,
                program_data,
                system_drive,
                app_data,
                local_app_data,
            },
            capabilities: capabilities::probe_capabilities(),
            data_root,
        }
    }

    /// 显式指定数据根（便携模式相对路径或测试注入）。
    #[must_use]
    pub fn with_data_root(mut self, root: PathBuf) -> Self {
        self.data_root = root;
        self
    }

    /// 数据根路径（配置与缓存均位于其下，ADR-004）。
    #[must_use]
    pub fn data_root(&self) -> &PathBuf {
        &self.data_root
    }
}

impl PlatformProvider for WindowsProvider {
    fn capabilities(&self) -> PlatformCapabilities {
        self.capabilities.clone()
    }

    fn clock(&self) -> &dyn Clock {
        &self.clock
    }

    fn paths(&self) -> SystemPaths {
        self.paths.clone()
    }
}

impl AppSourceProvider for WindowsProvider {
    fn scan_registry_views(&self) -> Vec<RawAppRecord> {
        let outcome = registry::uninstall_keys::scan_uninstall_views();
        outcome.log_degradations();
        outcome.records
    }

    fn scan_msi_products(&self) -> Vec<RawAppRecord> {
        let outcome = registry::installer_products::scan_msi_products();
        outcome.log_degradations();
        outcome.records
    }

    fn scan_store_packages(&self) -> StoreScanOutcome {
        appx::scan_store_packages()
    }
}

impl IconProvider for WindowsProvider {
    fn extract_icon(&self, spec: &IconSpec) -> Option<IconData> {
        icons::extract_icon(spec)
    }

    fn cache_dir(&self) -> PathBuf {
        icons::cache_dir(&self.data_root)
    }
}

/// 读取非空环境变量为路径。
fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// 把 `%SystemDrive%` 的 `C:` 形态补成 `C:\`（`C:` 在 Rust 里不是绝对路径）。
fn drive_root(drive: Option<PathBuf>) -> PathBuf {
    let text = drive
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "C:".to_string());
    let trimmed = text.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        PathBuf::from(r"C:\")
    } else {
        PathBuf::from(format!("{trimmed}\\"))
    }
}

#[cfg(test)]
mod tests {
    use super::WindowsProvider;
    use uninstaller_core::provider::{IconProvider, PlatformProvider};

    #[test]
    fn provider_exposes_probed_paths_clock_and_icon_cache() {
        let provider = WindowsProvider::new();
        let paths = provider.paths();
        assert!(paths.windows_dir.is_absolute());
        assert!(paths.system_drive.is_absolute());
        let capabilities = provider.capabilities();
        assert!(capabilities.registry_uninstall);
        assert!(provider.clock().now_utc() > 0);
        assert!(provider.cache_dir().is_absolute());
    }
}
