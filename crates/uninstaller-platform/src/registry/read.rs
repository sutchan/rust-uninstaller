// crates/uninstaller-platform/src/registry/read.rs v0.1.0
//! 卸载键字段解析与 `RawAppRecord` 组装：单个损坏键/字段只记 Warn 并降级。
//!
//! 字段读取经 [`FieldReader`] 注入（真实 `RegKey` 或内存表），
//! 因此「损坏键/不可读字段 → 降级但不中断」（AC-01-4）可纯逻辑单测。

use uninstaller_core::errors::codes::SCAN_SOURCE_DEGRADED;
use uninstaller_core::provider::records::RawAppRecord;
use uninstaller_core::types::app::AppArch;
use uninstaller_core::types::group::{AppSource, AppSourceKind};
use winreg::RegKey;

use crate::registry::fields::{decode_dword, decode_reg_string, FieldReader, RegKeyReader};
use crate::registry::RegistryDegradation;

/// 需按 `REG_SZ` 读取的字符串字段（下标与下方 `field(...)` 取值一一对应）。
const STRING_FIELDS: [&str; 12] = [
    "DisplayName",
    "Publisher",
    "DisplayVersion",
    "UninstallString",
    "QuietUninstallString",
    "ModifyPath",
    "InstallLocation",
    "InstallDate",
    "ProductCode",
    "URLInfoAbout",
    "URLUpdateInfo",
    "URLHelpLink",
];
/// 需按 `REG_DWORD` 读取的布尔开关字段。
const FLAG_FIELDS: [&str; 4] = [
    "SystemComponent",
    "NoRemove",
    "NoModify",
    "WindowsInstaller",
];
/// `ERROR_FILE_NOT_FOUND`：字段缺失属正常情况，不记降级。
const ERROR_FILE_NOT_FOUND: u32 = 2;
/// `ERROR_ACCESS_DENIED`：来源受限，置 `limited_access` 标记。
const ERROR_ACCESS_DENIED: u32 = 5;

/// 把卸载子键解析为 `RawAppRecord`（真实注册表入口）。
pub fn build_record(
    key: &RegKey,
    source_key: &str,
    kind: AppSourceKind,
    arch: AppArch,
) -> (RawAppRecord, Vec<RegistryDegradation>) {
    let reader = RegKeyReader { key };
    build_record_from(&reader, source_key, kind, arch)
}

/// 纯逻辑组装：任一字段损坏只产出一条降级记录，不影响同键其它字段与后续键（AC-01-4）。
pub fn build_record_from(
    reader: &dyn FieldReader,
    source_key: &str,
    kind: AppSourceKind,
    arch: AppArch,
) -> (RawAppRecord, Vec<RegistryDegradation>) {
    let mut degradations = Vec::new();
    let mut limited_access = false;
    let mut texts: Vec<Option<String>> = Vec::with_capacity(STRING_FIELDS.len());
    for name in STRING_FIELDS {
        let text = match reader.raw(name) {
            Ok(value) => match decode_reg_string(&value.vtype, &value.bytes) {
                Some(text) => Some(text),
                None => {
                    degradations.push(degrade(source_key, name, "注册表值类型或编码异常"));
                    None
                }
            },
            Err(code) => {
                note_error(
                    code,
                    source_key,
                    name,
                    &mut limited_access,
                    &mut degradations,
                );
                None
            }
        };
        texts.push(text);
    }
    let mut flags = [false; FLAG_FIELDS.len()];
    for (idx, name) in FLAG_FIELDS.iter().enumerate() {
        let value = read_dword_field(
            reader,
            name,
            source_key,
            &mut limited_access,
            &mut degradations,
        );
        flags[idx] = value.unwrap_or(0) != 0;
    }
    let estimated_size_kb = read_dword_field(
        reader,
        "EstimatedSize",
        source_key,
        &mut limited_access,
        &mut degradations,
    )
    .map(u64::from);
    let [system_component, no_remove, no_modify, windows_installer] = flags;
    let mut product_code = field(&texts, 8);
    // WindowsInstaller=1 且 ProductCode 缺失时，卸载键叶子即为 ProductCode
    if windows_installer && product_code.is_empty() {
        if let Some(leaf) = source_key.rsplit('\\').next() {
            if leaf.starts_with('{') && leaf.ends_with('}') {
                product_code = leaf.to_string();
            }
        }
    }
    let rec = RawAppRecord {
        source: Some(AppSource::new(kind, source_key, limited_access)),
        display_name: field(&texts, 0),
        publisher: field(&texts, 1),
        display_version: field(&texts, 2),
        install_location: field(&texts, 6),
        uninstall_command: field(&texts, 3),
        quiet_uninstall_command: field(&texts, 4),
        modify_command: field(&texts, 5),
        product_code,
        install_date: field(&texts, 7),
        estimated_size_kb,
        system_component,
        no_remove,
        no_modify,
        hidden: system_component || no_remove,
        url_info_about: field(&texts, 9),
        url_update_info: field(&texts, 10),
        url_help: field(&texts, 11),
        architecture: arch,
        is_appx: false,
    };
    (rec, degradations)
}

/// 取第 `idx` 个字符串字段（缺失或解码失败即为空串）。
fn field(texts: &[Option<String>], idx: usize) -> String {
    texts.get(idx).and_then(|v| v.clone()).unwrap_or_default()
}

/// 读取 `REG_DWORD` 字段；缺失返回 `None` 且不记降级，类型/长度异常记降级。
fn read_dword_field(
    reader: &dyn FieldReader,
    name: &str,
    source_key: &str,
    limited_access: &mut bool,
    degradations: &mut Vec<RegistryDegradation>,
) -> Option<u32> {
    match reader.raw(name) {
        Ok(value) => match decode_dword(&value.vtype, &value.bytes) {
            Some(number) => Some(number),
            None => {
                degradations.push(degrade(source_key, name, "注册表 DWORD 值类型或长度异常"));
                None
            }
        },
        Err(code) => {
            note_error(code, source_key, name, limited_access, degradations);
            None
        }
    }
}

/// 记录一次字段读取失败：缺失不记降级，拒绝访问额外置 `limited_access`。
fn note_error(
    code: u32,
    source_key: &str,
    name: &str,
    limited_access: &mut bool,
    degradations: &mut Vec<RegistryDegradation>,
) {
    if code == ERROR_FILE_NOT_FOUND {
        return;
    }
    if code == ERROR_ACCESS_DENIED {
        *limited_access = true;
    }
    degradations.push(degrade(
        source_key,
        name,
        &format!("字段读取失败（Win32 错误码 {code}）"),
    ));
}

/// 构造一条字段级降级记录（稳定码 `scan.source_degraded`）。
fn degrade(target: &str, name: &str, message: &str) -> RegistryDegradation {
    RegistryDegradation {
        target: format!("{target}\\{name}"),
        code: SCAN_SOURCE_DEGRADED.stable,
        message: message.to_string(),
    }
}
