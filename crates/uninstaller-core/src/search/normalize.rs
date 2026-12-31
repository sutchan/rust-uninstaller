// crates/uninstaller-core/src/search/normalize.rs v0.1.0
//! 名称与路径归一化（docs/DATA-MODEL.md §1、§3.1 第 1/5 条、docs/ARCHITECTURE.md §15.4）。
//!
//! `norm()` 的确定性映射子集：去零宽字符 → 全角转半角 → 去控制字符（含 `U+001F`）
//! → 折叠连续空白为单个空格 → `trim` → `to_lowercase()`。
//! **未实现完整 NFKC**（如连字、带圈数字、半角片假名的兼容分解）：`docs/ARCHITECTURE.md`
//! §15.1 的依赖表未包含 `unicode-normalization`，且 Windows 显示名/发布者的实际差异集中在
//! 全角与零宽字符；完整 NFKC 需架构师先裁新增依赖再接入（已记入 `docs/STATE.md`）。

/// 判断是否为需要剥离的零宽字符（`U+200B..=U+200D`、`U+FEFF`、`U+2060`）。
fn is_zero_width(c: char) -> bool {
    matches!(c, '\u{200B}'..='\u{200D}' | '\u{FEFF}' | '\u{2060}')
}

/// 全角 ASCII（`U+FF01..=U+FF5E`）与全角空格（`U+3000`）转半角。
fn to_halfwidth(c: char) -> char {
    match c {
        '\u{3000}' => ' ',
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        _ => c,
    }
}

/// 名称归一化（用于搜索、去重、风险判定；**不**用于显示）。
#[must_use]
pub fn normalize_name(input: &str) -> String {
    // 1) 去零宽 + 全角转半角 + 去控制字符（U+001F 单元分隔符属控制字符，一并删除，防注入）
    let cleaned: String = input
        .chars()
        .filter(|c| !is_zero_width(*c))
        .map(to_halfwidth)
        .filter(|c| !c.is_control())
        .collect();
    // 2) 折叠连续空白为单个空格（split_whitespace 覆盖 Unicode 空白），3) trim + lowercase
    let mut out = String::with_capacity(cleaned.len());
    for token in cleaned.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&token.to_lowercase());
    }
    out
}

/// 路径比较键归一化（`docs/DATA-MODEL.md` §1）：统一分隔符、剥离长路径前缀、
/// 去尾部 `\`、小写化。仅用于比较/去重/白名单匹配，不用于显示。
#[must_use]
pub fn normalize_path_for_compare(path: &str) -> String {
    let trimmed = path.trim().trim_matches('"').replace('/', "\\");
    // 剥离长路径/设备前缀（\\?\ 与 \??\）
    let stripped = trimmed
        .strip_prefix("\\\\?\\")
        .or_else(|| trimmed.strip_prefix("\\??\\"))
        .unwrap_or(&trimmed);
    // 折叠重复分隔符（保留 UNC 前导双反斜杠）
    let mut folded = String::with_capacity(stripped.len());
    let mut prev_sep = false;
    for (idx, ch) in stripped.chars().enumerate() {
        if ch == '\\' {
            // 保留 UNC 前导的第二个反斜杠（idx==1 且当前已累积一个反斜杠）
            if prev_sep && !(idx == 1 && folded.len() == 1) {
                continue;
            }
            prev_sep = true;
        } else {
            prev_sep = false;
        }
        folded.extend(ch.to_lowercase());
    }
    // 去尾部反斜杠（保留 X:\ 这类根路径的 "x:" 语义：统一去掉尾部 \ 以便比较）
    while folded.len() > 1 && folded.ends_with('\\') {
        folded.pop();
    }
    folded
}

/// 若字符串是"盘符根"（如 `c:\`），比较键为 `c:`；否则为小写无尾分隔符路径。
#[must_use]
pub fn is_drive_root_compare_key(compare_key: &str) -> bool {
    compare_key.len() == 2 && compare_key.ends_with(':')
}
