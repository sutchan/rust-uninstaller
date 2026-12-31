// crates/uninstaller-core/src/policy/safe/path.rs v0.1.0
//! 安全路径新类型：词法规范化 + 词法层拒绝（docs/ARCHITECTURE.md §8、§8.3 第 1~2 步）。

use crate::errors::codes;
use crate::errors::CoreError;
use crate::search::normalize::normalize_path_for_compare;

/// 已通过词法层校验的 Windows 绝对路径。
///
/// 规范化步骤（等价于 `GetFullPathNameW` 的纯词法部分）：折叠 `.`/`..`、合并重复分隔符、
/// 去掉尾部分隔符（根目录保留 `X:\`）、统一使用 `\`。保留原始大小写用于显示，
/// 比较时使用小写比较键。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SafePath {
    normalized: String,
    compare_key: String,
}

/// 词法错误工厂（`op` 固定为 `safe_path`）。
fn reject(code: crate::errors::ErrorCode, raw: &str, message: &str) -> CoreError {
    CoreError::new(code, "safe_path", raw.to_string(), "hint.check_path", message)
}

impl SafePath {
    /// 构造并规范化；失败时返回 `policy.path_traversal` 或 `policy.protected_hit`。
    pub fn new(raw: &str) -> Result<Self, CoreError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(reject(codes::POLICY_PROTECTED_HIT, raw, "路径为空"));
        }
        if trimmed.chars().any(char::is_control) {
            return Err(reject(codes::POLICY_PROTECTED_HIT, raw, "路径包含控制字符"));
        }
        // 剥离长路径/设备前缀后做安全检查（`\\?\C:\...` 的 `?` 不属于非法字符）
        let (long_prefix, body) = match trimmed
            .strip_prefix("\\\\?\\")
            .or_else(|| trimmed.strip_prefix("\\??\\"))
        {
            Some(rest) => ("\\\\?\\", rest),
            None => ("", trimmed),
        };
        if body.chars().any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*')) {
            return Err(reject(codes::POLICY_PROTECTED_HIT, raw, "路径包含 Windows 非法字符"));
        }
        // 解析根：盘符绝对路径 或 UNC（\\server\share）
        let (root, rest) = if let Some(parts) = split_drive(body) {
            (parts.0, parts.1)
        } else if let Some(unc_rest) = body.strip_prefix("\\\\") {
            let mut segs = unc_rest.split(['\\', '/']);
            let server = segs.next().unwrap_or("");
            let share = segs.next().unwrap_or("");
            if server.is_empty() || share.is_empty() {
                return Err(reject(codes::POLICY_PROTECTED_HIT, raw, "UNC 路径缺少服务器或共享名"));
            }
            let consumed = server.len() + 1 + share.len();
            let rest = unc_rest.get(consumed..).unwrap_or("");
            (format!("\\\\{server}\\{share}"), rest)
        } else {
            return Err(reject(codes::POLICY_PROTECTED_HIT, raw, "路径必须为盘符绝对路径或 UNC 路径"));
        };

        let mut parts: Vec<&str> = Vec::new();
        for seg in rest.split(['\\', '/']) {
            match seg {
                "" | "." => continue,
                ".." => {
                    // `..` 逃逸到根之上 → 拒绝（防词法穿越）
                    if parts.pop().is_none() {
                        return Err(reject(codes::POLICY_PATH_TRAVERSAL, raw, "路径 `..` 逃逸出根目录"));
                    }
                }
                other => {
                    validate_component(other, raw)?;
                    parts.push(other);
                }
            }
        }
        let normalized = if parts.is_empty() {
            if root.starts_with("\\\\") {
                root
            } else {
                format!("{root}\\")
            }
        } else {
            let sep = if root.ends_with('\\') { "" } else { "\\" };
            format!("{root}{sep}{}", parts.join("\\"))
        };
        let normalized = format!("{long_prefix}{normalized}");
        let compare_key = normalize_path_for_compare(&normalized);
        Ok(Self { normalized, compare_key })
    }

    /// 规范化后的路径（保留原始大小写，用于显示与写操作入参）。
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.normalized
    }

    /// 比较键（小写、无长路径前缀、无尾分隔符）。
    #[must_use]
    pub fn compare_key(&self) -> &str {
        &self.compare_key
    }

    /// 最后一段名称（根路径返回 `None`）。
    #[must_use]
    pub fn file_name(&self) -> Option<&str> {
        let key = self.compare_key();
        if is_root_key(key) {
            return None;
        }
        self.normalized.rsplit('\\').next().filter(|s| !s.is_empty())
    }

    /// 消费为规范化字符串。
    #[must_use]
    pub fn into_string(self) -> String {
        self.normalized
    }
}

/// 盘符绝对路径：`X:\...`（或 `X:/...`）→ `(X:, 剩余段)`。
fn split_drive(body: &str) -> Option<(String, &str)> {
    let bytes = body.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        Some((body[..2].to_string(), &body[3..]))
    } else {
        None
    }
}

/// 单段校验：ADS 流名（含 `:`）与保留设备名一律拒绝。
fn validate_component(seg: &str, raw: &str) -> Result<(), CoreError> {
    if seg.contains(':') {
        return Err(reject(codes::POLICY_PATH_TRAVERSAL, raw, "路径包含 NTFS 备用数据流（ADS）"));
    }
    if is_reserved_device(seg) {
        return Err(reject(codes::POLICY_PATH_TRAVERSAL, raw, "路径包含保留设备名"));
    }
    Ok(())
}

/// 保留设备名判定（`CON`/`NUL`/`COM1`…，忽略扩展名与尾部空格/点）。
fn is_reserved_device(seg: &str) -> bool {
    let stem = seg.split('.').next().unwrap_or(seg).trim_end_matches([' ', '.']);
    let upper = stem.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$") {
        return true;
    }
    let bytes = upper.as_bytes();
    if bytes.len() == 4 && (upper.starts_with("COM") || upper.starts_with("LPT")) {
        return matches!(bytes[3], b'1'..=b'9');
    }
    false
}

/// 比较键是否为根（`c:` 或 `\\\\server\\share`）。
fn is_root_key(key: &str) -> bool {
    key.len() == 2 && key.ends_with(':') || key.starts_with("\\\\") && key.matches('\\').count() == 3
}
