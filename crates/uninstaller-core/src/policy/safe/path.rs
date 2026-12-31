// crates/uninstaller-core/src/policy/safe/path.rs v0.1.0
//! 安全路径新类型：词法规范化 + 词法层拒绝（docs/ARCHITECTURE.md §8、§8.3 第 1~2 步）。

use crate::errors::codes;
use crate::errors::CoreError;
use crate::search::normalize::normalize_path_for_compare;

#[path = "path_rules.rs"]
mod path_rules;

use path_rules::{is_root_key, split_drive, validate_component};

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
pub(super) fn reject(code: crate::errors::ErrorCode, raw: &str, message: &str) -> CoreError {
    CoreError::new(
        code,
        "safe_path",
        raw.to_string(),
        "hint.check_path",
        message,
    )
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
        if body
            .chars()
            .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
        {
            return Err(reject(
                codes::POLICY_PROTECTED_HIT,
                raw,
                "路径包含 Windows 非法字符",
            ));
        }
        // 解析根：盘符绝对路径 或 UNC（\\server\share）
        let (root, rest) = if let Some(parts) = split_drive(body) {
            (parts.0, parts.1)
        } else if let Some(unc_rest) = body.strip_prefix("\\\\") {
            let mut segs = unc_rest.split(['\\', '/']);
            let server = segs.next().unwrap_or("");
            let share = segs.next().unwrap_or("");
            if server.is_empty() || share.is_empty() {
                return Err(reject(
                    codes::POLICY_PROTECTED_HIT,
                    raw,
                    "UNC 路径缺少服务器或共享名",
                ));
            }
            let consumed = server.len() + 1 + share.len();
            let rest = unc_rest.get(consumed..).unwrap_or("");
            (format!("\\\\{server}\\{share}"), rest)
        } else {
            return Err(reject(
                codes::POLICY_PROTECTED_HIT,
                raw,
                "路径必须为盘符绝对路径或 UNC 路径",
            ));
        };

        let mut parts: Vec<&str> = Vec::new();
        for seg in rest.split(['\\', '/']) {
            match seg {
                "" | "." => continue,
                ".." => {
                    // `..` 逃逸到根之上 → 拒绝（防词法穿越）
                    if parts.pop().is_none() {
                        return Err(reject(
                            codes::POLICY_PATH_TRAVERSAL,
                            raw,
                            "路径 `..` 逃逸出根目录",
                        ));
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
        Ok(Self {
            normalized,
            compare_key,
        })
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
        self.normalized
            .rsplit('\\')
            .next()
            .filter(|s| !s.is_empty())
    }

    /// 消费为规范化字符串。
    #[must_use]
    pub fn into_string(self) -> String {
        self.normalized
    }
}
