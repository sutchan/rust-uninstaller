// crates/uninstaller-platform/src/windows_impl.rs v0.1.0
//! Windows 平台提供者骨架（`PlatformProvider` 的 Windows 实现起点）。
//!
//! 本文件按 docs/ARCHITECTURE.md §7.1 实现顶层入口（能力、时钟、系统路径）：
//! - 能力判定以**探测**为准（ADR-010），骨架期仅能确定「注册表读取」在所有受支持系统可用，
//!   其余能力（MSI / Store / ETW / 任务计划 / 嵌套 Job / DPI）先保持 `false`，
//!   待 T09 接入实际探测后逐个置位；
//! - 系统路径取自进程环境变量（`WINDIR` 等），缺失时回退到标准默认值（`C:\Windows` 等），
//!   保证 core 的保护表构造永远有输入。

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use uninstaller_core::provider::records::{PlatformCapabilities, SystemPaths, Timestamp};
use uninstaller_core::provider::{Clock, PlatformProvider};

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

/// Windows 平台提供者（顶层入口）。
#[derive(Clone, Debug)]
pub struct WindowsProvider {
    clock: SystemClock,
    paths: SystemPaths,
}

impl Default for WindowsProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsProvider {
    /// 从进程环境变量组装系统路径（`WINDIR`、`ProgramFiles`、`ProgramFiles(x86)`、
    /// `ProgramData`、`SystemDrive`、`APPDATA`、`LOCALAPPDATA`）。
    #[must_use]
    pub fn new() -> Self {
        let system_drive = env_path("SystemDrive").unwrap_or_else(|| PathBuf::from(r"C:"));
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
        }
    }
}

impl PlatformProvider for WindowsProvider {
    fn capabilities(&self) -> PlatformCapabilities {
        // 骨架期：仅声明所有受支持系统都必然具备的能力；其余项由 T09 的探测实现置位
        PlatformCapabilities {
            registry_uninstall: true,
            ..PlatformCapabilities::default()
        }
    }

    fn clock(&self) -> &dyn Clock {
        &self.clock
    }

    fn paths(&self) -> SystemPaths {
        self.paths.clone()
    }
}

/// 读取非空环境变量为路径。
fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::WindowsProvider;
    use uninstaller_core::provider::PlatformProvider;

    #[test]
    fn provider_exposes_probed_paths_and_clock() {
        let provider = WindowsProvider::new();
        let paths = provider.paths();
        assert!(
            paths.windows_dir.is_absolute(),
            "WINDIR 应为绝对路径: {:?}",
            paths.windows_dir
        );
        assert!(paths.system_drive.is_absolute());
        let capabilities = provider.capabilities();
        assert!(capabilities.registry_uninstall);
        assert!(provider.clock().now_utc() > 0);
    }
}
