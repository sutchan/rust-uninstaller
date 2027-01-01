// crates/uninstaller-app/src/ui/tests_ids.rs v0.1.0
//! 语义化 id 登记表审计（`docs/UI-UX-SPEC.md` §10，QG-06 可维护性）。
//!
//! 三条断言：① 全表 33 个 id 与文档一致且无重复；② `M1_IMPLEMENTED` 是 `ALL` 的子集；
//! ③ `M1_IMPLEMENTED` 里每个 id **确实在 `src/ui` 的渲染代码里出现**（防止"常量存在即视为已实现"）。

use std::path::{Path, PathBuf};

use super::ids;

fn collect_ui_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_ui_sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// `src/ui` 下除 `ids.rs` 与 `tests_*.rs` 之外的源码拼接（渲染代码的真实出现位置）。
fn render_sources() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("ui");
    let mut files = Vec::new();
    collect_ui_sources(&root, &mut files);
    files.sort();
    let mut joined = String::new();
    for file in files {
        let name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if name == "ids.rs" || name.starts_with("tests_") {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&file) {
            joined.push_str(&text);
            joined.push('\n');
        }
    }
    joined
}

#[test]
fn id_table_is_unique_and_matches_spec() {
    assert_eq!(ids::ALL.len(), 33, "UI-UX-SPEC §10 固定 33 个语义 id");
    let mut seen = ids::ALL.to_vec();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), ids::ALL.len(), "ids::ALL 存在重复 id");
}

#[test]
fn implemented_ids_are_subset_of_all() {
    for id in ids::M1_IMPLEMENTED {
        assert!(ids::ALL.contains(id), "{id} 未登记在 ids::ALL");
    }
}

#[test]
fn implemented_ids_are_actually_rendered() {
    let sources = render_sources();
    assert!(!sources.is_empty(), "未读到任何 ui 源码");
    for id in ids::M1_IMPLEMENTED {
        // 渲染代码既可能直接写字符串，也可能引用 ids 常量；两种都算真实接线。
        let direct = sources.matches(&format!("\"{id}\"")).count();
        let constant = id.replace('-', "_").to_uppercase();
        let via_const = sources.contains(&format!("ids::{constant}"));
        assert!(
            direct > 0 || via_const,
            "{id} 在 M1_IMPLEMENTED 中但 src/ui 渲染代码未使用（既无字面量也无 ids::{constant}）"
        );
    }
}
