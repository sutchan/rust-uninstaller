// crates/uninstaller-core/src/policy/safe/path_rules.rs v0.1.0
//! `SafePath` 的词法规则辅助函数：盘符解析、单段校验、保留设备名判定与根键判定。

use crate::errors::codes;
use crate::errors::CoreError;

use super::reject;

/// 盘符绝对路径：`X:\...`（或 `X:/...`）→ `(X:, 剩余段)`。
pub(super) fn split_drive(body: &str) -> Option<(String, &str)> {
    let bytes = body.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        Some((body[..2].to_string(), &body[3..]))
    } else {
        None
    }
}

/// 单段校验：ADS 流名（含 `:`）与保留设备名一律拒绝。
pub(super) fn validate_component(seg: &str, raw: &str) -> Result<(), CoreError> {
    if seg.contains(':') {
        return Err(reject(
            codes::POLICY_PATH_TRAVERSAL,
            raw,
            "路径包含 NTFS 备用数据流（ADS）",
        ));
    }
    if is_reserved_device(seg) {
        return Err(reject(
            codes::POLICY_PATH_TRAVERSAL,
            raw,
            "路径包含保留设备名",
        ));
    }
    Ok(())
}

/// 保留设备名判定（`CON`/`NUL`/`COM1`…，忽略扩展名与尾部空格/点）。
fn is_reserved_device(seg: &str) -> bool {
    let stem = seg
        .split('.')
        .next()
        .unwrap_or(seg)
        .trim_end_matches([' ', '.']);
    let upper = stem.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return true;
    }
    let bytes = upper.as_bytes();
    if bytes.len() == 4 && (upper.starts_with("COM") || upper.starts_with("LPT")) {
        return matches!(bytes[3], b'1'..=b'9');
    }
    false
}

/// 比较键是否为根（`c:` 或 `\\\\server\\share`）。
pub(super) fn is_root_key(key: &str) -> bool {
    key.len() == 2 && key.ends_with(':')
        || key.starts_with("\\\\") && key.matches('\\').count() == 3
}
