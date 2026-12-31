// crates/uninstaller-core/src/policy/protected.rs v0.1.0
//! 保护白名单/黑名单判定（docs/ARCHITECTURE.md §8.2，纯判定无 I/O）。
//!
//! core 不读取环境变量：根目录（`%WINDIR%`、`%ProgramFiles%` 等）由 platform 在装配期
//! 探测后注入 [`ProtectedRules`]，因此本模块可在任意平台单测。

use crate::search::normalize::{normalize_name, normalize_path_for_compare};

use super::protected_lists::{
    PROGRAM_DATA_PROTECTED_SUBDIRS, PROTECTED_PROCESSES, PROTECTED_PUBLISHERS,
    PROTECTED_REGISTRY_PREFIXES, PROTECTED_SERVICES, SYSTEM_DRIVE_PROTECTED,
};

/// 系统关键目录根（比较键，已小写去尾分隔符）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtectedRules {
    windows_dir: String,
    program_files: String,
    program_files_x86: String,
    program_data: String,
    system_drive: String,
}

impl ProtectedRules {
    /// 由系统目录构造（入参可为任意大小写/带尾分隔符的原始路径）。
    pub fn new(
        windows_dir: &str,
        program_files: &str,
        program_files_x86: &str,
        program_data: &str,
        system_drive: &str,
    ) -> Self {
        Self {
            windows_dir: normalize_path_for_compare(windows_dir),
            program_files: normalize_path_for_compare(program_files),
            program_files_x86: normalize_path_for_compare(program_files_x86),
            program_data: normalize_path_for_compare(program_data),
            system_drive: normalize_path_for_compare(system_drive),
        }
    }

    /// 测试与降级场景使用的标准根目录（`C:\Windows` 等）。
    #[must_use]
    pub fn standard() -> Self {
        Self::new(
            r"C:\Windows",
            r"C:\Program Files",
            r"C:\Program Files (x86)",
            r"C:\ProgramData",
            r"C:\",
        )
    }

    /// 路径是否落在受保护目录内（前缀匹配，带分隔符边界）。
    #[must_use]
    pub fn is_protected_path(&self, path: &str) -> bool {
        let key = normalize_path_for_compare(path);
        if key.is_empty() {
            return false;
        }
        // %WINDIR% 整棵子树
        if under(&key, &self.windows_dir) {
            return true;
        }
        // Program Files\Common Files 与 WindowsApps
        if under(&key, &join(&self.program_files, "common files"))
            || under(&key, &join(&self.program_files, "windowsapps"))
        {
            return true;
        }
        if under(&key, &join(&self.program_files_x86, "common files")) {
            return true;
        }
        // ProgramData\Microsoft
        for sub in PROGRAM_DATA_PROTECTED_SUBDIRS {
            if under(&key, &join(&self.program_data, sub)) {
                return true;
            }
        }
        // 系统盘根下的受保护目录
        for sub in SYSTEM_DRIVE_PROTECTED {
            if under(&key, &join(&self.system_drive, sub)) {
                return true;
            }
        }
        false
    }

    /// 注册表键是否落在受保护分支。
    ///
    /// 例外（`docs/ARCHITECTURE.md` §8.2）：`HKLM\SYSTEM\CurrentControlSet\Services\<服务>` 允许
    /// 由 `ProtectedOps` 经 `critical`（非 locked）流程删除；`Windows NT\CurrentVersion\Uninstall\<项>`
    /// 属目标应用自有卸载项，允许清理。
    #[must_use]
    pub fn is_protected_registry(&self, key: &str) -> bool {
        let k = normalize_reg_key(key);
        if k.is_empty() {
            return false;
        }
        // HKCR 顶层根键本身受保护（删除子键允许）
        if k == "hkcr" {
            return true;
        }
        if k.starts_with("hklm\\system\\currentcontrolset\\services\\")
            && k.matches('\\').count() == 4
        {
            return false; // 目标服务键本身
        }
        if k.starts_with("hklm\\software\\microsoft\\windows nt\\currentversion\\uninstall\\") {
            return false; // 目标应用自有卸载项
        }
        PROTECTED_REGISTRY_PREFIXES.iter().any(|p| under(&k, p))
    }

    /// 发布者是否受保护（归一化后精确匹配；配合 `group == System` 使用）。
    #[must_use]
    pub fn is_protected_publisher(&self, publisher: &str) -> bool {
        let norm = normalize_name(publisher);
        PROTECTED_PUBLISHERS.iter().any(|p| *p == norm)
    }

    /// 进程映像名是否受保护（永不终止）。
    #[must_use]
    pub fn is_protected_process(&self, process_name: &str) -> bool {
        let norm = normalize_name(process_name);
        let with_ext = if norm.ends_with(".exe") {
            norm.clone()
        } else {
            format!("{norm}.exe")
        };
        PROTECTED_PROCESSES
            .iter()
            .any(|p| *p == norm || *p == with_ext)
    }

    /// 服务名是否受保护（删除请求直接拒绝）。
    #[must_use]
    pub fn is_protected_service(&self, service_name: &str) -> bool {
        let norm = normalize_name(service_name);
        PROTECTED_SERVICES.iter().any(|s| *s == norm)
    }
}

/// `child` 是否等于 `prefix` 或位于其子树（`\` 边界）。
fn under(child: &str, prefix: &str) -> bool {
    if prefix.is_empty() {
        return false;
    }
    child == prefix
        || child
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('\\'))
}

/// 拼接比较键（处理根路径带/不带尾分隔符）。
fn join(root: &str, sub: &str) -> String {
    if root.ends_with('\\') {
        format!("{root}{sub}")
    } else {
        format!("{root}\\{sub}")
    }
}

/// 注册表键的通用比较键（小写、折叠分隔符、去尾分隔符）。
fn normalize_reg_key(key: &str) -> String {
    let lowered = key
        .trim()
        .trim_matches('\\')
        .replace('/', "\\")
        .to_lowercase();
    let mut out = String::with_capacity(lowered.len());
    for ch in lowered.chars() {
        if ch == '\\' && out.ends_with('\\') {
            continue;
        }
        out.push(ch);
    }
    out.trim_end_matches('\\').to_string()
}
