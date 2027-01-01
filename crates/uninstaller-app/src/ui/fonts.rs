// crates/uninstaller-app/src/ui/fonts.rs v0.1.1
//! 中文字形加载（T12 基线）：egui 内置字体不含 CJK，简中文案需要系统字体回退。
//!
//! 只从系统字体目录读取，不打包字体文件（许可证与体积原因，D9）；
//! 首选单文件 TTF（TTC 集合字体在 ab_glyph 下不保证可解析），全部缺失时保持默认字体。

use std::sync::Arc;

/// 候选字体（按优先级，均位于 `C:\Windows\Fonts`）。
const CANDIDATES: [&str; 4] = [
    "C:\\Windows\\Fonts\\Deng.ttf",
    "C:\\Windows\\Fonts\\simhei.ttf",
    "C:\\Windows\\Fonts\\simfang.ttf",
    "C:\\Windows\\Fonts\\msyh.ttc",
];

/// 符号回退字体：`▲ ▼ ● ≈ ✕` 等几何/符号字形（CJK 字体不保证覆盖）。
const SYMBOL_FONT: &str = "C:\\Windows\\Fonts\\seguisym.ttf";

/// 检测到的字体路径（`None` 表示系统无可用 CJK 单文件字体）。
#[must_use]
pub fn detect() -> Option<&'static str> {
    CANDIDATES
        .iter()
        .copied()
        .find(|path| std::path::Path::new(path).is_file())
}

/// 把中文字体与符号回退字体注册进上下文（重复调用无副作用）。
pub fn install(ctx: &egui::Context) {
    let Some(path) = detect() else {
        tracing::warn!("未找到系统中文字体，界面可能显示豆腐块");
        return;
    };
    let Ok(bytes) = std::fs::read(path) else {
        tracing::warn!(path, "中文字体读取失败");
        return;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "cjk".to_owned(),
        Arc::new(egui::FontData::from_owned(bytes)),
    );
    let mut fallbacks = vec!["cjk".to_owned()];
    if let Ok(symbols) = std::fs::read(SYMBOL_FONT) {
        fonts.font_data.insert(
            "symbols".to_owned(),
            Arc::new(egui::FontData::from_owned(symbols)),
        );
        fallbacks.push("symbols".to_owned());
    }
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        let list = fonts.families.entry(family).or_default();
        for (offset, name) in fallbacks.iter().enumerate() {
            list.insert(offset, name.clone());
        }
    }
    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::detect;

    #[test]
    fn system_cjk_font_is_available() {
        // 本机（Win10 x64 中文环境）必须能找到单文件 CJK 字体，否则界面文案无法渲染。
        assert!(detect().is_some(), "系统缺少可用的中文字体");
    }
}
