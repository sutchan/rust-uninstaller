// crates/uninstaller-platform/src/registry/tests.rs v0.1.0
//! 注册表数据源的纯逻辑单测：字段解码与字段级降级（AC-01-4）。
//!
//! 用内存 [`FieldReader`] 替代真实 `RegKey` 句柄，不接触系统注册表，
//! 因此这些用例不依赖 Windows SDK 即可 `cargo check --tests`。

#![allow(clippy::unwrap_used)]

use uninstaller_core::types::app::AppArch;
use uninstaller_core::types::group::AppSourceKind;
use winreg::enums::RegType;

use super::fields::{decode_dword, decode_reg_string, FieldReader, RawFieldValue};
use super::read::build_record_from;

/// UTF-16LE 字节（含 NUL 结尾，与注册表字符串值形态一致）。
fn wide(text: &str) -> Vec<u8> {
    let mut bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    bytes.extend_from_slice(&[0, 0]);
    bytes
}

fn value(vtype: RegType, bytes: Vec<u8>) -> RawFieldValue {
    RawFieldValue { vtype, bytes }
}

fn dword(number: u32) -> RawFieldValue {
    RawFieldValue {
        vtype: RegType::REG_DWORD,
        bytes: number.to_le_bytes().to_vec(),
    }
}

/// 内存字段表：先查显式错误码，再查字段值，未登记字段返回 2（`ERROR_FILE_NOT_FOUND`）。
struct MapReader {
    fields: Vec<(&'static str, RawFieldValue)>,
    errors: Vec<(&'static str, u32)>,
}

impl FieldReader for MapReader {
    fn raw(&self, name: &str) -> Result<RawFieldValue, u32> {
        if let Some((_, code)) = self.errors.iter().find(|(n, _)| *n == name) {
            return Err(*code);
        }
        self.fields
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.clone())
            .ok_or(2)
    }
}

#[test]
fn decode_reg_string_covers_utf16le_and_rejects_bad_type_or_length() {
    assert_eq!(
        decode_reg_string(&RegType::REG_SZ, &wide("Contoso")),
        Some("Contoso".to_string())
    );
    assert_eq!(
        decode_reg_string(&RegType::REG_EXPAND_SZ, &wide(r"%ProgramFiles%\App")),
        Some(r"%ProgramFiles%\App".to_string())
    );
    assert_eq!(
        decode_reg_string(&RegType::REG_DWORD, &wide("Contoso")),
        None,
        "非字符串类型不解析"
    );
    assert_eq!(
        decode_reg_string(&RegType::REG_SZ, &[b'A', 0, b'B']),
        None,
        "奇数长度视为损坏"
    );
    assert_eq!(decode_reg_string(&RegType::REG_SZ, &[0]), None);
    assert_eq!(
        decode_reg_string(&RegType::REG_SZ, &wide("   ")),
        None,
        "空白值按缺失处理"
    );
    assert_eq!(decode_reg_string(&RegType::REG_SZ, &[]), None);
}

#[test]
fn decode_dword_requires_reg_dword_and_four_bytes() {
    assert_eq!(
        decode_dword(&RegType::REG_DWORD, &2048u32.to_le_bytes()),
        Some(2048)
    );
    assert_eq!(decode_dword(&RegType::REG_SZ, &2048u32.to_le_bytes()), None);
    assert_eq!(decode_dword(&RegType::REG_DWORD, &[1, 2, 3]), None);
    assert_eq!(decode_dword(&RegType::REG_DWORD, &[]), None);
}

#[test]
fn build_record_from_degrades_corrupt_field_and_keeps_other_fields() {
    // DisplayName 类型异常（REG_DWORD 而非 REG_SZ）、EstimatedSize 长度异常（3 字节）
    let reader = MapReader {
        fields: vec![
            ("DisplayName", value(RegType::REG_DWORD, vec![1, 0, 0, 0])),
            ("Publisher", value(RegType::REG_SZ, wide("Contoso"))),
            (
                "InstallLocation",
                value(RegType::REG_SZ, wide(r"C:\Program Files\App")),
            ),
            ("EstimatedSize", value(RegType::REG_DWORD, vec![1, 2, 3])),
        ],
        errors: vec![],
    };
    let (rec, degradations) = build_record_from(
        &reader,
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{A}",
        AppSourceKind::RegistryUninstall64,
        AppArch::X64,
    );
    assert!(rec.display_name.is_empty(), "损坏字段不阻断记录构造");
    assert_eq!(rec.publisher, "Contoso", "同键其它字段照常解析");
    assert_eq!(rec.install_location, r"C:\Program Files\App");
    assert_eq!(rec.estimated_size_kb, None);
    assert_eq!(degradations.len(), 2, "只对损坏字段记降级，缺失字段不记");
    assert!(degradations
        .iter()
        .any(|d| d.target.ends_with(r"\DisplayName") && d.code == "scan.source_degraded"));
    assert!(degradations
        .iter()
        .any(|d| d.target.ends_with(r"\EstimatedSize")));
    assert_eq!(
        rec.source.as_ref().map(|s| s.limited_access),
        Some(false),
        "类型异常不等同于权限受限"
    );
}

#[test]
fn build_record_from_marks_limited_access_only_for_access_denied() {
    let reader = MapReader {
        fields: vec![(
            "DisplayName",
            value(RegType::REG_SZ, wide("Restricted App")),
        )],
        // 5 = ERROR_ACCESS_DENIED，87 = ERROR_INVALID_PARAMETER
        errors: vec![("UninstallString", 5), ("DisplayVersion", 87)],
    };
    let (rec, degradations) = build_record_from(
        &reader,
        r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{B}",
        AppSourceKind::RegistryUninstall64,
        AppArch::Neutral,
    );
    assert_eq!(rec.display_name, "Restricted App");
    let source = rec.source.unwrap();
    assert!(source.limited_access, "ERROR_ACCESS_DENIED 须标记来源受限");
    assert_eq!(degradations.len(), 2, "两个读取失败的字段各记一条降级");
    assert!(degradations
        .iter()
        .all(|d| d.code == "scan.source_degraded"));
    assert!(degradations.iter().any(|d| d.message.contains('5')));
    assert!(degradations.iter().any(|d| d.message.contains("87")));
}

#[test]
fn build_record_from_reads_flags_size_and_installer_product_leaf() {
    let guid_key = concat!(
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\",
        "{11111111-1111-4111-8111-111111111111}"
    );
    let reader = MapReader {
        fields: vec![
            ("DisplayName", value(RegType::REG_SZ, wide("MSI Sample"))),
            ("SystemComponent", dword(1)),
            ("NoModify", dword(1)),
            ("WindowsInstaller", dword(1)),
            ("EstimatedSize", dword(2048)),
        ],
        errors: vec![],
    };
    let (rec, degradations) =
        build_record_from(&reader, guid_key, AppSourceKind::MsiProduct, AppArch::X64);
    assert!(degradations.is_empty(), "字段齐全且合法时不产生降级");
    assert!(
        rec.system_component && rec.hidden,
        "SystemComponent=1 同时标记隐藏"
    );
    assert!(!rec.no_remove);
    assert!(rec.no_modify);
    assert_eq!(rec.estimated_size_kb, Some(2048));
    assert_eq!(
        rec.product_code, "{11111111-1111-4111-8111-111111111111}",
        "WindowsInstaller=1 且 ProductCode 缺失时用键叶子兜底"
    );
}
