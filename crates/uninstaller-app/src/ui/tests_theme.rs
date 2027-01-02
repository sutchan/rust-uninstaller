// crates/uninstaller-app/src/ui/tests_theme.rs v0.1.0
//! `ui/theme.rs` 的对照度复核用例（TC-THEME-005，`docs/UI-UX-SPEC.md` §7.1 注）。
//!
//! 只在测试期编译；阈值口径：正文 ≥4.5:1、非文本控件边界（含 `border.default`
//! 分隔线与输入框边框）≥3:1，且 `border.default` 仍明显弱于 `border.strong`。

use super::theme::{apply, color, contrast_ratio, Mode, TOKENS};
use egui::Context;

fn ratio(token: &str, against: &str, mode: Mode) -> f32 {
    let fg = color(token, mode).expect("token 存在");
    let bg = color(against, mode).expect("token 存在");
    contrast_ratio(fg, bg)
}

const TEXT_PAIRS: &[(&str, &str)] = &[
    ("text.primary", "bg.base"),
    ("text.primary", "bg.surface"),
    ("text.primary", "bg.surface_alt"),
    ("text.secondary", "bg.base"),
    ("text.secondary", "bg.surface"),
    ("text.muted", "bg.surface"),
    ("text.muted", "bg.base"),
    ("accent.on_primary", "accent.primary"),
    ("state.danger", "bg.surface"),
    ("state.warning", "bg.surface"),
    ("state.success", "bg.surface"),
    ("state.info", "bg.surface"),
];

#[test]
fn every_token_parses_in_both_modes() {
    for (name, _) in TOKENS {
        for mode in [Mode::Light, Mode::Dark] {
            assert!(color(name, mode).is_some(), "{name} / {mode:?} 无法解析");
        }
    }
    assert_eq!(TOKENS.len(), 16, "token 数量须与 UI-UX-SPEC §7.1 一致");
}

#[test]
fn text_pairs_meet_wcag_aa() {
    for mode in [Mode::Light, Mode::Dark] {
        for (fg, bg) in TEXT_PAIRS {
            let value = ratio(fg, bg, mode);
            assert!(value >= 4.5, "{mode:?} {fg} on {bg} = {value:.2} < 4.5");
        }
    }
}

#[test]
fn border_strong_meets_non_text_threshold() {
    for mode in [Mode::Light, Mode::Dark] {
        for bg in ["bg.surface", "bg.base"] {
            let value = ratio("border.strong", bg, mode);
            assert!(
                value >= 3.0,
                "{mode:?} border.strong on {bg} = {value:.2} < 3.0"
            );
        }
    }
}

#[test]
fn border_default_meets_non_text_threshold_and_stays_weaker() {
    for mode in [Mode::Light, Mode::Dark] {
        for bg in ["bg.surface", "bg.base"] {
            let weak = ratio("border.default", bg, mode);
            assert!(
                weak >= 3.0,
                "{mode:?} border.default on {bg} = {weak:.2} < 3.0"
            );
        }
        let weak = ratio("border.default", "bg.surface", mode);
        let strong = ratio("border.strong", "bg.surface", mode);
        assert!(
            weak < strong,
            "{mode:?} border.default 应弱于 border.strong（{weak:.2} vs {strong:.2}）"
        );
    }
}

#[test]
fn apply_is_idempotent_and_uses_tokens() {
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let ctx = Context::default();
        ctx.set_theme(theme);
        let mode = Mode::of(theme == egui::Theme::Dark);
        apply(&ctx);
        let first = ctx.global_style().visuals.panel_fill;
        assert_eq!(first, color("bg.base", mode).expect("token"));
        assert_eq!(
            ctx.global_style().visuals.window_fill,
            color("bg.surface", mode).expect("token")
        );
        apply(&ctx);
        assert_eq!(
            ctx.global_style().visuals.panel_fill,
            first,
            "重复应用不应变化"
        );
    }
}
