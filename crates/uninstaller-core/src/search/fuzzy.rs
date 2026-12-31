// crates/uninstaller-core/src/search/fuzzy.rs v0.1.0
//! 子序列模糊匹配与打分（FR-02、AC-02-4）。
//!
//! 规则：查询按空白分词，**每个词**都必须是候选文本（已归一化、多字段用空格连接）的
//! 子序列；允许大小写/空格/缩写差异（如 `vs code` 命中 `Visual Studio Code`）。
//! 打分只用于排序，不改变"是否命中"的判定。

use super::normalize::normalize_name;

const SCORE_TOKEN_BASE: u32 = 1;
const SCORE_WORD_BOUNDARY: u32 = 3;
const SCORE_CONTIGUOUS: u32 = 2;
const SCORE_EXACT_SUBSTRING: u32 = 20;
const SCORE_PREFIX: u32 = 10;

/// 词边界判定：索引 0 或前一字符为空白/常见分隔符。
fn is_boundary(prev: Option<char>) -> bool {
    match prev {
        None => true,
        Some(c) => matches!(c, ' ' | '-' | '_' | '.' | '/' | '\\' | '(' | '[') || c.is_whitespace(),
    }
}

/// 单 token 子序列打分；不命中返回 `None`。
fn score_token(token: &str, hay: &[char]) -> Option<u32> {
    let mut score = SCORE_TOKEN_BASE;
    let mut cursor = 0usize;
    let mut last_match: Option<usize> = None;
    for tc in token.chars() {
        let mut found = None;
        while cursor < hay.len() {
            let idx = cursor;
            cursor += 1;
            if hay[idx] == tc {
                found = Some(idx);
                break;
            }
        }
        let idx = found?;
        let prev = if idx == 0 { None } else { Some(hay[idx - 1]) };
        if is_boundary(prev) {
            score = score.saturating_add(SCORE_WORD_BOUNDARY);
        }
        if last_match == Some(idx.saturating_sub(1)) && idx > 0 {
            score = score.saturating_add(SCORE_CONTIGUOUS);
        }
        last_match = Some(idx);
    }
    Some(score)
}

/// 模糊匹配：命中返回得分（越大越靠前），不命中返回 `None`。
///
/// `candidate_fields` 为同一应用的多个可搜索字段（名称/发布者/安装路径），
/// 字段间以空格连接后做子序列匹配；空查询返回 `Some(0)`（不过滤）。
#[must_use]
pub fn fuzzy_match_fields(query: &str, candidate_fields: &[&str]) -> Option<u32> {
    let q = normalize_name(query);
    if q.is_empty() {
        return Some(0);
    }
    let joined = candidate_fields
        .iter()
        .map(|f| normalize_name(f))
        .filter(|f| !f.is_empty())
        .collect::<Vec<String>>()
        .join(" ");
    if joined.is_empty() {
        return None;
    }
    let hay: Vec<char> = joined.chars().collect();
    let mut total = 0u32;
    for token in q.split_whitespace() {
        total = total.saturating_add(score_token(token, &hay)?);
    }
    // 整串奖励：完全相等 > 子串包含 > 前缀
    if joined == q {
        total = total.saturating_add(SCORE_EXACT_SUBSTRING + SCORE_PREFIX);
    } else if joined.contains(&q) {
        total = total.saturating_add(SCORE_EXACT_SUBSTRING);
    } else if joined.starts_with(&q) {
        total = total.saturating_add(SCORE_PREFIX);
    }
    Some(total)
}

/// 单字段便捷入口。
#[must_use]
pub fn fuzzy_match(query: &str, candidate: &str) -> Option<u32> {
    fuzzy_match_fields(query, &[candidate])
}
