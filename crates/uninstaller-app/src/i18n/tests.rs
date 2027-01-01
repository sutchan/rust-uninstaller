// crates/uninstaller-app/src/i18n/tests.rs v0.1.0
//! i18n 基线单测（T14）：键格式、常量完整性、占位符替换，以及「界面无硬编码文案」源码扫描。

use super::*;

#[test]
fn domains_match_architecture_list() {
    assert_eq!(DOMAINS.len(), 12, "§15.6 规则 2 固定 12 个域");
}

#[test]
fn every_key_constant_is_valid_and_present_in_catalog() {
    for key in keys::ALL {
        assert!(is_valid_key(key), "键格式非法：{key}");
        assert!(catalog_zh_cn::lookup(key).is_some(), "缺少简中词条：{key}");
    }
}

#[test]
fn catalog_has_no_duplicate_or_invalid_keys() {
    let mut sorted = catalog_zh_cn::ENTRIES.to_vec();
    sorted.sort_by_key(|(key, _)| *key);
    for pair in sorted.windows(2) {
        assert_ne!(pair[0].0, pair[1].0, "词条键重复：{}", pair[0].0);
    }
    for (key, text) in catalog_zh_cn::ENTRIES {
        assert!(is_valid_key(key), "词条键格式非法：{key}");
        assert!(!text.trim().is_empty(), "词条正文不得为空：{key}");
    }
}

#[test]
fn invalid_keys_are_rejected() {
    assert!(!is_valid_key("menu"), "缺少对象段");
    assert!(!is_valid_key("Menu.file"), "大写不被接受");
    assert!(!is_valid_key("unknown.file.open"), "域前缀不在固定集合");
    assert!(is_valid_key("menu.file.open"));
    assert!(is_valid_key("btn.refresh"), "域 + 一段即可");
}

#[test]
fn placeholder_substitution_uses_positional_args() {
    let text = tf(keys::LABEL_SELECTED_COUNT, &["3"]);
    assert_eq!(text, "已选 3 项");
    let total = tf(keys::LABEL_TOTAL, &["353", "28.3 GB"]);
    assert_eq!(total, "共 353 项 · 合计 28.3 GB");
}

#[test]
fn fallback_chain_returns_zh_cn_for_missing_locale() {
    // 繁中/英文词条属 M5：当前应回退 zh-CN 而非显示键名。
    let expected = catalog_zh_cn::lookup(keys::BTN_REFRESH).expect("厨房词条必须存在");
    assert_eq!(t_in(Locale::En, keys::BTN_REFRESH), expected);
}

/// 扫描 `src/ui/**`：`//` 注释之外不得出现含中文字符的字符串字面量（AC-09-1）。
#[test]
fn ui_sources_have_no_hardcoded_chinese_text() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
    let mut offenders = Vec::new();
    collect_offenders(&root, &mut offenders);
    assert!(
        offenders.is_empty(),
        "界面源码存在硬编码中文文案：{offenders:#?}"
    );
}

fn collect_offenders(dir: &std::path::Path, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_offenders(&path, out);
            continue;
        }
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if name.contains("tests") {
            continue;
        }
        let Ok(source) = std::fs::read_to_string(&path) else {
            continue;
        };
        let mut in_tests = false;
        for (index, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap_or_default();
            // `#[cfg(test)]` 之后是同文件单测（断言文案不是界面文案）。
            if code.contains("#[cfg(test)]") {
                in_tests = true;
            }
            if in_tests {
                continue;
            }
            // 日志事件与断言文案不算界面文案，豁免。
            if ["tracing::", "assert", "panic!", "expect(", "unwrap_or"]
                .iter()
                .any(|marker| code.contains(marker))
            {
                continue;
            }
            for quote in code.match_indices('"') {
                let rest = &code[quote.0 + 1..];
                let literal: String = rest.chars().take_while(|c| *c != '"').collect();
                if literal
                    .chars()
                    .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))
                {
                    out.push(format!("{}:{} {literal}", path.display(), index + 1));
                }
            }
        }
    }
}
