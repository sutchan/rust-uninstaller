// crates/uninstaller-platform/src/registry/fields.rs v0.1.0
//! 注册表原始值解码与字段来源抽象（真实 `RegKey` / 内存表两种实现）。
//!
//! 把「读取字段原始值 → 解码」与 `RawAppRecord` 组装解耦，使 AC-01-4 的
//! 「损坏键/不可读字段只记 Warn + 降级且不中断扫描」可在不接触真实注册表的前提下单测。

use winreg::enums::RegType;
use winreg::RegKey;

/// 一条注册表原始值（类型 + 字节），与 `RegKey` 句柄解耦，便于纯逻辑单测。
#[derive(Clone, Debug)]
pub struct RawFieldValue {
    /// 值类型（`REG_SZ` / `REG_EXPAND_SZ` / `REG_DWORD` 等）。
    pub vtype: RegType,
    /// 原始字节（字符串为 UTF-16LE，DWORD 为小端 4 字节）。
    pub bytes: Vec<u8>,
}

/// 字段来源：成功返回原始值，失败返回 Win32 错误码（2 未找到、5 拒绝访问、其它见系统表）。
pub trait FieldReader {
    /// 读取指定字段的原始值。
    fn raw(&self, name: &str) -> Result<RawFieldValue, u32>;
}

/// 真实注册表实现：把 `RegKey::get_raw_value` 适配为 [`FieldReader`]。
pub struct RegKeyReader<'a> {
    /// 目标卸载子键句柄。
    pub key: &'a RegKey,
}

impl FieldReader for RegKeyReader<'_> {
    fn raw(&self, name: &str) -> Result<RawFieldValue, u32> {
        match self.key.get_raw_value(name) {
            Ok(value) => {
                let bytes: &[u8] = value.bytes.as_ref();
                Ok(RawFieldValue {
                    vtype: value.vtype,
                    bytes: bytes.to_vec(),
                })
            }
            Err(err) => {
                let code = err.raw_os_error().unwrap_or(0);
                Err(u32::try_from(code).unwrap_or(0))
            }
        }
    }
}

/// 解码 UTF-16LE 字符串值（仅 `REG_SZ` / `REG_EXPAND_SZ`；类型不符、长度异常或空白值返回 `None`）。
#[must_use]
pub fn decode_reg_string(vtype: &RegType, bytes: &[u8]) -> Option<String> {
    if !matches!(vtype, RegType::REG_SZ | RegType::REG_EXPAND_SZ) {
        return None;
    }
    // 少于 2 字节或奇数长度都不可能是合法 UTF-16LE 码元序列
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

/// 解码 `REG_DWORD` 为 `u32`；类型不符或长度不为 4 字节返回 `None`。
#[must_use]
pub fn decode_dword(vtype: &RegType, bytes: &[u8]) -> Option<u32> {
    if *vtype != RegType::REG_DWORD {
        return None;
    }
    let four: [u8; 4] = bytes.try_into().ok()?;
    Some(u32::from_le_bytes(four))
}
