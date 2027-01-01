// crates/uninstaller-app/src/i18n/mod.rs v0.1.0
//! 界面文案基线（T14，`docs/ARCHITECTURE.md` §15.6 / PRD AC-09-1）。
//!
//! 口径：界面只允许通过 [`keys`] 的常量取文案；`zh-CN` 是唯一已审校词条表，
//! 缺失词条沿回退链（自身 → `zh-CN`）查找，命中非首选语言记 **Debug**，
//! 整条链都缺失才显示键名并记 **Warn**。键命名 `<域>.<对象>.<动作或状态>`，
//! 域前缀必须落在 §15.6 规则 2 的 12 个固定域内。

pub mod keys;

mod catalog_zh_cn;

use uninstaller_core::i18n::Locale;

/// 固定域前缀（`docs/ARCHITECTURE.md` §15.6 规则 2；键格式单测用）。
#[cfg(test)]
pub const DOMAINS: [&str; 12] = [
    "error",
    "log",
    "cleanup.reason",
    "dialog",
    "wizard",
    "btn",
    "label",
    "menu",
    "status",
    "hint",
    "banner",
    "tray",
];

/// 键是否合法：域前缀命中固定集合，去掉域后至少还有一段（`对象`，可再跟 `动作或状态`），
/// 字符限于小写字母/数字/下划线与分隔点。
#[cfg(test)]
#[must_use]
pub fn is_valid_key(key: &str) -> bool {
    let Some(rest) = DOMAINS
        .iter()
        .find_map(|domain| key.strip_prefix(domain).and_then(|r| r.strip_prefix('.')))
    else {
        return false;
    };
    !rest.is_empty()
        && !rest.starts_with('.')
        && !rest.ends_with('.')
        && rest
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
}

/// 在某语言词条表中查找（不回退）。
#[must_use]
fn lookup_table(locale: Locale, key: &str) -> Option<&'static str> {
    match locale {
        // 繁中与英文词条属 M5（FR-09 余量），M1 只落 zh-CN 基线。
        Locale::ZhCn => catalog_zh_cn::lookup(key),
        Locale::ZhHant | Locale::En => None,
    }
}

/// 按回退链取词条：命中非首选语言记 Debug，整条链缺失返回键名并记 Warn。
#[must_use]
pub fn t_in(locale: Locale, key: &'static str) -> &'static str {
    for (index, candidate) in locale.chain().into_iter().enumerate() {
        if let Some(text) = lookup_table(candidate, key) {
            if index > 0 {
                tracing::debug!(key, locale = candidate.code(), "i18n 词条缺失，已回退");
            }
            return text;
        }
    }
    tracing::warn!(key, locale = locale.code(), "i18n 词条缺失，已显示键名");
    key
}

/// 当前界面语言（M1 恒为简中；T14 之后由 `AppConfig.language` 驱动）。
#[must_use]
pub const fn current_locale() -> Locale {
    Locale::ZhCn
}

/// 取当前语言的词条（最常用入口）。
#[must_use]
pub fn t(key: &'static str) -> &'static str {
    t_in(current_locale(), key)
}

/// 取词条并替换 `{0}`/`{1}` 位置占位符（§15.6 规则 3：不使用命名占位符）。
#[must_use]
pub fn tf(key: &'static str, args: &[&str]) -> String {
    let mut text = t(key).to_string();
    for (index, value) in args.iter().enumerate() {
        text = text.replace(&format!("{{{index}}}"), value);
    }
    text
}

#[cfg(test)]
mod tests;
