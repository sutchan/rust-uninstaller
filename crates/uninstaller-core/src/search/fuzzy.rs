// crates/uninstaller-core/src/search/fuzzy.rs v0.1.0
//! 子序列模糊匹配与打分（FR-02 规则 1、AC-02-4、NFR-01 搜索 ≤100ms）。
//!
//! 规则：查询按空白分词，**每个词**都必须是候选文本的子序列；允许大小写/空格/缩写差异
//! （如 `vscode` 命中 `Visual Studio Code`）。打分只用于排序，不改变「是否命中」的判定。
//!
//! 性能口径：匹配器 [`Matcher`] 在循环外**只构建一次**（查询归一化+分词），
//! 单条条目只在原字符串上做字符扫描，不拼接、不分配中间串——万级条目逐键过滤依赖此约束。

use super::normalize::normalize_name;

const SCORE_TOKEN_BASE: u32 = 1;
const SCORE_WORD_BOUNDARY: u32 = 3;
const SCORE_CONTIGUOUS: u32 = 2;
const SCORE_EXACT: u32 = 30;
const SCORE_CONTAINS: u32 = 20;
const SCORE_PREFIX: u32 = 10;

/// 词边界判定：索引 0 或前一字符为空白/常见分隔符。
fn is_boundary(prev: Option<char>) -> bool {
    match prev {
        None => true,
        Some(c) => matches!(c, ' ' | '-' | '_' | '.' | '/' | '\\' | '(' | '[') || c.is_whitespace(),
    }
}

/// 预编译的查询匹配器（同一查询在万级条目上复用）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Matcher {
    query: String,
    tokens: Vec<Vec<char>>,
}

impl Matcher {
    /// 归一化查询并分词；空查询不产生 token（`score` 恒返回 `Some(0)`）。
    #[must_use]
    pub fn new(query: &str) -> Self {
        let query = normalize_name(query);
        let tokens = query
            .split_whitespace()
            .map(|token| token.chars().collect::<Vec<char>>())
            .collect();
        Self { query, tokens }
    }

    /// 归一化后的查询串（整串奖励用）。
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// 无 token（空查询）：不过滤。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// 打分：`primary` 须为**已归一化**的显示名；`extras` 为其余可搜索字段（发布者/路径/命令）。
    ///
    /// 整串奖励只看 `primary`（名称），避免发布者/路径的长串把弱相关条目顶到前面。
    #[must_use]
    pub fn score(&self, primary: &str, extras: &[&str]) -> Option<u32> {
        if self.tokens.is_empty() {
            return Some(0);
        }
        let mut total = 0u32;
        for token in &self.tokens {
            total = total.saturating_add(score_token(token, primary, extras)?);
        }
        Some(total.saturating_add(bonus(self.query(), primary)))
    }
}

/// 整串奖励：完全相等 > 子串包含 > 前缀。
fn bonus(query: &str, primary: &str) -> u32 {
    if primary == query {
        SCORE_EXACT + SCORE_PREFIX
    } else if primary.contains(query) {
        SCORE_CONTAINS
    } else if primary.starts_with(query) {
        SCORE_PREFIX
    } else {
        0
    }
}

/// 单 token 在「名称 + 附加字段」序列上的子序列扫描；字段之间按空格分隔计边界。
fn score_token(token: &[char], primary: &str, extras: &[&str]) -> Option<u32> {
    let fields = std::iter::once(primary).chain(extras.iter().copied());
    let mut hay = fields.flat_map(|field| field.chars().chain(std::iter::once(' ')));
    let mut score = SCORE_TOKEN_BASE;
    let mut last_match: Option<usize> = None;
    let mut prev: Option<char> = None;
    let mut index = 0usize;
    for wanted in token {
        let mut matched = false;
        for current in hay.by_ref() {
            let position = index;
            index += 1;
            // ASCII 走零成本折叠；非 ASCII 取小写首字符（中文等单映射字符不分配堆内存）
            let folded = if current.is_ascii() {
                current.to_ascii_lowercase()
            } else {
                current.to_lowercase().next().unwrap_or(current)
            };
            if folded == *wanted {
                if is_boundary(prev) {
                    score = score.saturating_add(SCORE_WORD_BOUNDARY);
                }
                if last_match == Some(position.saturating_sub(1)) && position > 0 {
                    score = score.saturating_add(SCORE_CONTIGUOUS);
                }
                last_match = Some(position);
                prev = Some(folded);
                matched = true;
                break;
            }
            prev = Some(folded);
        }
        if !matched {
            return None;
        }
    }
    Some(score)
}

/// 多字段模糊匹配：首个字段作为名称主字段（内部归一化），其余字段参与子序列扫描。
#[must_use]
pub fn fuzzy_match_fields(query: &str, candidate_fields: &[&str]) -> Option<u32> {
    let matcher = Matcher::new(query);
    if matcher.is_empty() {
        return Some(0);
    }
    let primary = candidate_fields.first().copied().unwrap_or("");
    let primary_norm = normalize_name(primary);
    let extras = candidate_fields.get(1..).unwrap_or(&[]);
    matcher.score(&primary_norm, extras)
}

/// 单字段便捷入口。
#[must_use]
pub fn fuzzy_match(query: &str, candidate: &str) -> Option<u32> {
    fuzzy_match_fields(query, &[candidate])
}
