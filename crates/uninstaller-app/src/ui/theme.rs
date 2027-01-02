// crates/uninstaller-app/src/ui/theme.rs v0.1.0
//! 主题 color token（`docs/UI-UX-SPEC.md` §7.1）与对比度复核（TC-THEME-005）。
//!
//! token 名与色值以 `docs/UI-UX-SPEC.md` §7.1 为唯一来源；组件不得硬编码色值。
//! `border.strong` 与 `border.default` 均按 TC-THEME-005 复核结论达非文本边界 ≥3:1，
//! 且 `border.default` 仍明显弱于 `border.strong`（层次不变）。

use egui::{Color32, Context};

/// 主题明暗两态（「跟随系统」在启动时解析成其中之一）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 明色。
    Light,
    /// 暗色。
    Dark,
}

impl Mode {
    /// 由 egui 的暗色标志解析。
    #[must_use]
    pub fn of(dark_mode: bool) -> Self {
        if dark_mode {
            Self::Dark
        } else {
            Self::Light
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Light => 0,
            Self::Dark => 1,
        }
    }
}

/// `(token, [明色, 暗色])`，顺序与 `docs/UI-UX-SPEC.md` §7.1 表格一致。
pub const TOKENS: &[(&str, [&str; 2])] = &[
    ("bg.base", ["#F5F6F8", "#16181C"]),
    ("bg.surface", ["#FFFFFF", "#1E2126"]),
    ("bg.surface_alt", ["#EDEFF2", "#262A31"]),
    ("border.default", ["#868B94", "#737B89"]),
    ("border.strong", ["#7F858F", "#7A8290"]),
    ("text.primary", ["#1A1C1F", "#E6E8EB"]),
    ("text.secondary", ["#4B5158", "#B5BAC2"]),
    ("text.muted", ["#5F666E", "#9AA1AA"]),
    ("accent.primary", ["#1F5FBF", "#6BA6FF"]),
    ("accent.on_primary", ["#FFFFFF", "#0E1116"]),
    ("state.danger", ["#B3261E", "#FF6B60"]),
    ("state.warning", ["#7A5200", "#E2B93B"]),
    ("state.success", ["#1E6B3A", "#4CC38A"]),
    ("state.info", ["#1F4E79", "#7FB3E8"]),
    ("state.disabled_bg", ["#E4E7EB", "#23272D"]),
    ("state.disabled_fg", ["#8A9099", "#6C7278"]),
];

/// 取 token 颜色（未知 token 返回 `None`，不做兜底色，避免掩盖拼写错误）。
#[must_use]
pub fn color(token: &str, mode: Mode) -> Option<Color32> {
    let entry = TOKENS.iter().find(|(name, _)| *name == token)?;
    parse_hex(entry.1[mode.index()])
}

/// 解析 `#RRGGBB`。
#[must_use]
pub fn parse_hex(raw: &str) -> Option<Color32> {
    let hex = raw.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok();
    Some(Color32::from_rgb(byte(0)?, byte(2)?, byte(4)?))
}

/// WCAG 相对亮度（sRGB → 线性化后加权）。仅供 TC-THEME-005 复核用例使用。
#[cfg(test)]
#[must_use]
pub fn relative_luminance(color: Color32) -> f32 {
    let channel = |value: u8| {
        let c = f32::from(value) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// WCAG 对比度（`(L1 + 0.05) / (L2 + 0.05)`，结果 1.0~21.0）。仅供 TC-THEME-005 复核用例使用。
#[cfg(test)]
#[must_use]
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// 把 token 应用到 egui 视觉样式（仅色值，不改布局与间距）；已是目标值时不重复写。
pub fn apply(ctx: &Context) {
    let mode = Mode::of(ctx.theme() == egui::Theme::Dark);
    let Some(panel) = color("bg.base", mode) else {
        return;
    };
    if ctx.global_style().visuals.panel_fill == panel {
        return;
    }
    let surface = color("bg.surface", mode).unwrap_or(panel);
    let alt = color("bg.surface_alt", mode).unwrap_or(panel);
    let border = color("border.default", mode);
    let text = color("text.primary", mode);
    ctx.global_style_mut(|style| {
        let visuals = &mut style.visuals;
        visuals.panel_fill = panel;
        visuals.window_fill = surface;
        visuals.extreme_bg_color = alt;
        visuals.faint_bg_color = alt;
        if let Some(border) = border {
            visuals.window_stroke.color = border;
        }
        visuals.override_text_color = text;
    });
}
