// crates/uninstaller-core/src/policy/safe/key.rs v0.1.0
//! 安全注册表键新类型：词法规范化 + 词法层拒绝（docs/ARCHITECTURE.md §8、§8.3 第 2 步）。

use crate::errors::codes;
use crate::errors::CoreError;

/// 允许的注册表根缩写（规范化输出使用大写）。
const ROOTS: [&str; 5] = ["HKLM", "HKCU", "HKCR", "HKU", "HKCC"];

/// 已通过词法层校验的注册表全限定键路径（形如 `HKLM\SOFTWARE\...`）。
///
/// 构造只做词法层面校验（根缩写、分隔符折叠、非法字符），不做 I/O；
/// 是否存在与最终路径复核由 platform 执行端负责。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SafeRegKey {
    normalized: String,
    compare_key: String,
    root: &'static str,
}

/// 词法错误工厂（`op` 固定为 `safe_reg_key`）。
fn reject(code: crate::errors::ErrorCode, raw: &str, message: &str) -> CoreError {
    CoreError::new(
        code,
        "safe_reg_key",
        raw.to_string(),
        "hint.check_path",
        message,
    )
}

impl SafeRegKey {
    /// 构造并规范化注册表键路径。
    pub fn new(raw: &str) -> Result<Self, CoreError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(reject(codes::POLICY_PROTECTED_HIT, raw, "注册表键为空"));
        }
        if trimmed.chars().any(|c| c.is_control()) {
            return Err(reject(
                codes::POLICY_PROTECTED_HIT,
                raw,
                "注册表键包含控制字符",
            ));
        }
        let unified = trimmed.replace('/', "\\");
        let mut segs = unified.split('\\').filter(|s| !s.is_empty());
        let root_raw = segs.next().unwrap_or("");
        let root = ROOTS
            .iter()
            .find(|r| r.eq_ignore_ascii_case(root_raw))
            .ok_or_else(|| {
                reject(
                    codes::POLICY_PROTECTED_HIT,
                    raw,
                    "注册表键必须以 HKLM/HKCU/HKCR/HKU/HKCC 开头",
                )
            })?;
        let mut tail: Vec<&str> = Vec::new();
        for seg in segs {
            let seg = seg.trim();
            if seg.is_empty() {
                continue;
            }
            if seg == "." || seg == ".." {
                return Err(reject(
                    codes::POLICY_PATH_TRAVERSAL,
                    raw,
                    "注册表键包含点段",
                ));
            }
            if seg
                .chars()
                .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
            {
                return Err(reject(
                    codes::POLICY_PROTECTED_HIT,
                    raw,
                    "注册表键包含非法字符",
                ));
            }
            tail.push(seg);
        }
        let normalized = if tail.is_empty() {
            root.to_string()
        } else {
            format!("{root}\\{}", tail.join("\\"))
        };
        let compare_key = normalized.to_lowercase();
        Ok(Self {
            normalized,
            compare_key,
            root: *root,
        })
    }

    /// 规范化后的键路径（根缩写大写）。
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.normalized
    }

    /// 小写比较键。
    #[must_use]
    pub fn compare_key(&self) -> &str {
        &self.compare_key
    }

    /// 根缩写（`HKLM`/`HKCU`/`HKCR`/`HKU`/`HKCC`）。
    #[must_use]
    pub fn root(&self) -> &'static str {
        self.root
    }

    /// 消费为规范化字符串。
    #[must_use]
    pub fn into_string(self) -> String {
        self.normalized
    }
}
