use super::{validate_language, LanguageSelection, Locale, DEFAULT_LOCALE, LOG_LANGUAGE_INVALID};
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
        assert_eq!(
            sel,
            LanguageSelection {
                locale: Locale::ZhCn,
                invalid: true
            },
            "raw={raw}"
        );
        assert!(sel.is_invalid());
        assert_eq!(sel.warn_code(), Some(ErrorCode::CONFIG_LANGUAGE_INVALID));
        assert_eq!(
            sel.warn_code().map(|c| c.stable),
            Some(LOG_LANGUAGE_INVALID)
        );
    }
}

#[test]
fn fallback_chain_is_dedup_and_targets_simplified_chinese() {
    assert_eq!(Locale::ZhCn.chain(), vec![Locale::ZhCn]);
    assert_eq!(Locale::ZhHant.chain(), vec![Locale::ZhHant, Locale::ZhCn]);
    assert_eq!(Locale::En.chain(), vec![Locale::En, Locale::ZhCn]);
    assert_eq!(Locale::En.fallback(), Locale::ZhCn);
}
