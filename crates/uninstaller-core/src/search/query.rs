// crates/uninstaller-core/src/search/query.rs v0.1.0
//! 搜索词规范化与长度截断（FR-02 规则 1 与异常分支；TC-SEARCH-005/006）。
//!
//! 界面只负责把输入框文本交给本模块：截断（>256 字符）与归一化（全角/零宽/多空格/大小写）
//! 都在 core 完成，保证 UI 与导出/批量场景使用同一判定。

use super::normalize::normalize_name;

/// 搜索词字符上限（`docs/PRD.md` FR-02 异常分支：超 256 字符截断并提示）。
pub const MAX_QUERY_CHARS: usize = 256;

/// 规范化后的搜索词。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    /// 原始输入（已按 [`MAX_QUERY_CHARS`] 截断，按字符而非字节截断，不切坏多字节字符）。
    pub raw: String,
    /// `normalize_name(raw)`：实际参与匹配的归一化键。
    pub norm: String,
    /// 输入是否被截断（`true` 时界面须给出「已截断」提示）。
    pub truncated: bool,
}

impl Query {
    /// 从用户输入构造：先按字符截断，再归一化。
    #[must_use]
    pub fn new(input: &str) -> Self {
        let truncated = input.chars().count() > MAX_QUERY_CHARS;
        let raw: String = input.chars().take(MAX_QUERY_CHARS).collect();
        let norm = normalize_name(&raw);
        Self {
            raw,
            norm,
            truncated,
        }
    }

    /// 空查询（归一化后为空 → 列表不过滤，恢复全量）。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.norm.is_empty()
    }

    /// 归一化键（`fuzzy_match_fields` 的查询入参）。
    #[must_use]
    pub fn normalized(&self) -> &str {
        &self.norm
    }
}

#[cfg(test)]
mod tests {
    use super::{Query, MAX_QUERY_CHARS};

    #[test]
    fn overlong_input_is_truncated_at_char_boundary() {
        let input: String = "微".repeat(300);
        let query = Query::new(&input);
        assert!(query.truncated);
        assert_eq!(query.raw.chars().count(), MAX_QUERY_CHARS);
        assert_eq!(query.raw.chars().next(), Some('微'));
    }

    #[test]
    fn normal_input_is_not_truncated_and_is_normalized() {
        let query = Query::new("  ＶＳ   Code\u{200b} ");
        assert!(!query.truncated);
        assert_eq!(query.raw, "  ＶＳ   Code\u{200b} ");
        assert_eq!(query.normalized(), "vs code");
        assert!(!query.is_empty());
        assert!(Query::new("   \u{200b} ").is_empty());
    }
}
