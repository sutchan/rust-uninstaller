// crates/uninstaller-core/src/i18n/mod.rs v0.1.0
//! i18n 基座：`Locale`、回退链与语言枚举校验（docs/ARCHITECTURE.md §15.6、
//! docs/DATA-MODEL.md §2.9、docs/API-REFERENCE.md §4 `ConfigService::validate_language`）。
//!
//! 语言优先级：**简体中文（默认/回退）→ 繁体中文 → 英文**。`html lang` 取值：
//! 简中 `zh`、繁中 `zh-Hant`、英文 `en`。枚举校验为**严格匹配**：未知代码、大小写变体、
//! 空串一律判为非法并回退 [`Locale::ZhCn`]，调用方据 [`LanguageSelection::invalid`] 记录
//! Warn 日志 `config.language_invalid`（本模块只提供稳定码与纯函数接口，不写日志、不做 I/O）。

use crate::errors::ErrorCode;
use crate::types::config::Language;

/// 语言枚举校验失败时的日志事件码（Warn 级，docs/ARCHITECTURE.md §15.6）。
pub const LOG_LANGUAGE_INVALID: &str = "config.language_invalid";

/// 默认语言与回退目标（简体中文）。
pub const DEFAULT_LOCALE: Locale = Locale::ZhCn;

/// 界面语言（三种，人工审校基线）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Locale {
    /// 简体中文（基线语言，回退目标；`html lang="zh"`）。
    ZhCn,
    /// 繁体中文（台湾用语；`html lang="zh-Hant"`）。
    ZhHant,
    /// 英文（`html lang="en"`）。
    En,
}

impl Default for Locale {
    fn default() -> Self {
        DEFAULT_LOCALE
    }
}

impl Locale {
    /// 全部支持语言，按优先级顺序排列（简中 → 繁中 → 英文）。
    pub const ALL: [Locale; 3] = [Locale::ZhCn, Locale::ZhHant, Locale::En];

    /// 配置/BCP 47 语言代码（`zh-CN` / `zh-Hant` / `en`，写入 `config.json` 与 `Language` 序列化一致）。
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::ZhHant => "zh-Hant",
            Self::En => "en",
        }
    }

    /// `html lang` 属性取值（简中 `zh`、繁中 `zh-Hant`、英文 `en`）。
    #[must_use]
    pub const fn html_lang(self) -> &'static str {
        match self {
            Self::ZhCn => "zh",
            Self::ZhHant => "zh-Hant",
            Self::En => "en",
        }
    }

    /// 严格按代码解析语言（大小写敏感；不接受空白填充以外的变体）。
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "zh-CN" => Some(Self::ZhCn),
            "zh-Hant" => Some(Self::ZhHant),
            "en" => Some(Self::En),
            _ => None,
        }
    }

    /// 由配置枚举取 `Locale`。
    #[must_use]
    pub const fn from_language(language: Language) -> Self {
        match language {
            Language::ZhCn => Self::ZhCn,
            Language::ZhHant => Self::ZhHant,
            Language::En => Self::En,
        }
    }

    /// 转回配置枚举。
    #[must_use]
    pub const fn to_language(self) -> Language {
        match self {
            Self::ZhCn => Language::ZhCn,
            Self::ZhHant => Language::ZhHant,
            Self::En => Language::En,
        }
    }

    /// 缺失词条时的回退语言（非简中一律回退简中）。
    #[must_use]
    pub const fn fallback(self) -> Self {
        DEFAULT_LOCALE
    }

    /// 回退链（`[自身, 简中]`；简中自身去重为 `[简中]`）。缺失词条沿链查找，
    /// 命中非首选语言记 Debug，整条链都缺失才显示键名并记 Warn。
    #[must_use]
    pub fn chain(self) -> Vec<Self> {
        if self == DEFAULT_LOCALE {
            vec![DEFAULT_LOCALE]
        } else {
            vec![self, DEFAULT_LOCALE]
        }
    }
}

/// 语言枚举校验结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LanguageSelection {
    /// 校验/回退后的语言（非法输入时为 [`Locale::ZhCn`]）。
    pub locale: Locale,
    /// 输入是否非法（`true` 时调用方须写 Warn `config.language_invalid`）。
    pub invalid: bool,
}

impl LanguageSelection {
    /// 校验是否发生回退。
    #[must_use]
    pub const fn is_invalid(self) -> bool {
        self.invalid
    }

    /// 发生回退时返回稳定日志码 [`ErrorCode::CONFIG_LANGUAGE_INVALID`]；合法时为 `None`。
    #[must_use]
    pub const fn warn_code(self) -> Option<ErrorCode> {
        if self.invalid {
            Some(ErrorCode::CONFIG_LANGUAGE_INVALID)
        } else {
            None
        }
    }
}

/// 语言枚举校验：`raw` 为配置文件或界面传入的语言字符串。
///
/// 严格匹配 `zh-CN` / `zh-Hant` / `en`；未知代码、大小写变体、空串一律回退 `zh-CN`
/// 并置 `invalid = true`（DATA-MODEL §2.9 枚举校验规则）。
#[must_use]
pub fn validate_language(raw: &str) -> LanguageSelection {
    match Locale::from_code(raw) {
        Some(locale) => LanguageSelection { locale, invalid: false },
        None => LanguageSelection { locale: DEFAULT_LOCALE, invalid: true },
    }
}

/// 便捷函数：只取回退后的语言（对应 `ConfigService::validate_language(raw) -> Locale`）。
#[must_use]
pub fn resolve_language(raw: &str) -> Locale {
    validate_language(raw).locale
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_LOCALE, Locale, LanguageSelection, LOG_LANGUAGE_INVALID, validate_language};
    use crate::errors::ErrorCode;

    #[test]
    fn locale_codes_and_html_lang_follow_documented_values() {
        assert_eq!(Locale::ZhCn.code(), "zh-CN");
        assert_eq!(Locale::ZhHant.code(), "zh-Hant");
        assert_eq!(Locale::En.code(), "en");
        assert_eq!(Locale::ZhCn.html_lang(), "zh");
        assert_eq!(Locale::ZhHant.html_lang(), "zh-Hant");
        assert_eq!(Locale::En.html_lang(), "en");
        assert_eq!(Locale::ALL, [Locale::ZhCn, Locale::ZhHant, Locale::En]);
        assert_eq!(Locale::default(), DEFAULT_LOCALE);
    }

    #[test]
    fn language_roundtrips_through_config_enum() {
        for locale in Locale::ALL {
            assert_eq!(Locale::from_language(locale.to_language()), locale);
            assert_eq!(Locale::from_code(locale.code()), Some(locale));
        }
    }

    #[test]
    fn strict_validation_accepts_only_exact_codes() {
        for code in ["zh-CN", "zh-Hant", "en"] {
            let sel = validate_language(code);
            assert!(!sel.invalid);
            assert_eq!(sel.locale.code(), code);
            assert!(sel.warn_code().is_none());
        }
    }

    #[test]
    fn invalid_values_fall_back_to_zh_cn_with_stable_code() {
        for raw in ["", "ZH-CN", "zh_cn", "zh-TW", "fr", " en", "en-US"] {
            let sel = validate_language(raw);
            assert_eq!(sel, LanguageSelection { locale: Locale::ZhCn, invalid: true }, "raw={raw}");
            assert!(sel.is_invalid());
            assert_eq!(sel.warn_code(), Some(ErrorCode::CONFIG_LANGUAGE_INVALID));
            assert_eq!(sel.warn_code().map(|c| c.stable), Some(LOG_LANGUAGE_INVALID));
        }
    }

    #[test]
    fn fallback_chain_is_dedup_and_targets_simplified_chinese() {
        assert_eq!(Locale::ZhCn.chain(), vec![Locale::ZhCn]);
        assert_eq!(Locale::ZhHant.chain(), vec![Locale::ZhHant, Locale::ZhCn]);
        assert_eq!(Locale::En.chain(), vec![Locale::En, Locale::ZhCn]);
        assert_eq!(Locale::En.fallback(), Locale::ZhCn);
    }
}
