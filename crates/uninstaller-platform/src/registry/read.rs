// crates/uninstaller-platform/src/registry/read.rs v0.1.0
//! 卸载键字段读取与 `RawAppRecord` 构造：单个损坏键/字段只记 Warn 并降级。

use uninstaller_core::provider::records::RawAppRecord;
use uninstaller_core::types::app::AppArch;
use uninstaller_core::types::group::{AppSource, AppSourceKind};
use winreg::enums::RegType;
use winreg::RegKey;

use crate::registry::RegistryDegradation;
use crate::win::io_error_tag;

/// 读取 REG_SZ / REG_EXPAND_SZ 字符串；类型不符或解码失败返回 `None`。
pub fn read_string(key: &RegKey, name: &str) -> Option<String> {
    let raw = key.get_raw_value(name).ok()?;
    decode_reg_string(&raw.vtype, raw.bytes.as_ref())
}

/// 读取 REG_DWORD 数值（其它类型返回 `None` 并记降级）。
pub fn read_u32(key: &RegKey, name: &str) -> Option<u32> {
    let raw = key.get_raw_value(name).ok()?;
    if raw.vtype != RegType::REG_DWORD || raw.bytes.len() != 4 {
        return None;
    }
    Some(u32::from_le_bytes([
        raw.bytes[0],
        raw.bytes[1],
        raw.bytes[2],
        raw.bytes[3],
    ]))
}

/// 把卸载子键解析为 `RawAppRecord`。
///
/// 任一字段损坏均仅产出一条降级记录，不影响同键其它字段与后续键（AC-01-4）。
pub fn build_record(
    key: &RegKey,
    source_key: &str,
    kind: AppSourceKind,
    arch: AppArch,
) -> (RawAppRecord, Vec<RegistryDegradation>) {
    let mut degradations = Vec::new();
    let mut limited_access = false;
    let mut fields: [Option<String>; 12] = std::array::from_fn(|_| None);
    let names = [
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
    for (idx, name) in names.iter().enumerate() {
        match key.get_raw_value(name) {
            Ok(raw) => {
                if let Some(text) = decode_reg_string(&raw.vtype, raw.bytes.as_ref()) {
                    fields[idx] = Some(text);
                } else {
                    degradations.push(degrade(source_key, name, "注册表值类型或编码异常"));
                }
            }
            Err(err) => {
                let raw = err.raw_os_error().unwrap_or(0);
                if raw == 2 {
                    // ERROR_FILE_NOT_FOUND：字段缺失属正常情况，不记 Warn
                    continue;
                }
                if raw == 5 {
                    limited_access = true;
                }
                degradations.push(RegistryDegradation {
                    target: format!("{source_key}\\{name}"),
                    code: "scan.source_degraded",
                    message: format!("字段读取失败: {}", io_error_tag(&err)),
                });
            }
        }
    }
    let flag = |name: &str| read_u32(key, name).unwrap_or(0) != 0;
    let system_component = flag("SystemComponent");
    let no_remove = flag("NoRemove");
    let no_modify = flag("NoModify");
    let windows_installer = flag("WindowsInstaller");
    let estimated_size_kb = read_u32(key, "EstimatedSize").map(u64::from);
    let mut product_code = fields[8].clone().unwrap_or_default();
    // WindowsInstaller=1 且 ProductCode 缺失时，反安装键叶子即为 ProductCode
    if windows_installer && product_code.is_empty() {
        if let Some(leaf) = source_key.rsplit('\\').next() {
            if leaf.starts_with('{') && leaf.ends_with('}') {
                product_code = leaf.to_string();
            }
        }
    }
    let rec = RawAppRecord {
        source: Some(AppSource::new(kind, source_key, limited_access)),
        display_name: fields[0].clone().unwrap_or_default(),
        publisher: fields[1].clone().unwrap_or_default(),
        display_version: fields[2].clone().unwrap_or_default(),
        install_location: fields[6].clone().unwrap_or_default(),
        uninstall_command: fields[3].clone().unwrap_or_default(),
        quiet_uninstall_command: fields[4].clone().unwrap_or_default(),
        modify_command: fields[5].clone().unwrap_or_default(),
        product_code,
        install_date: fields[7].clone().unwrap_or_default(),
        estimated_size_kb,
        system_component,
        no_remove,
        no_modify,
        hidden: system_component || no_remove,
        url_info_about: fields[9].clone().unwrap_or_default(),
        url_update_info: fields[10].clone().unwrap_or_default(),
        url_help: fields[11].clone().unwrap_or_default(),
        architecture: arch,
        is_appx: false,
    };
    (rec, degradations)
}

/// 解码 UTF-16LE 字符串值（仅 REG_SZ/REG_EXPAND_SZ）。
fn decode_reg_string(vtype: &RegType, bytes: &[u8]) -> Option<String> {
    if !matches!(vtype, RegType::REG_SZ | RegType::REG_EXPAND_SZ) {
        return None;
    }
    if bytes.len() < 2 || !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    let text = crate::win::from_wide_buf(&units);
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

/// 构造一条字段级降级记录。
fn degrade(target: &str, name: &str, message: &str) -> RegistryDegradation {
    RegistryDegradation {
        target: format!("{target}\\{name}"),
        code: "scan.source_degraded",
        message: message.to_string(),
    }
}
