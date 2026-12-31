// crates/uninstaller-core/src/policy/rule.rs v0.1.0
//! 规则 ID 常量与用户排除列表合并（docs/DATA-MODEL.md §3.5、docs/ARCHITECTURE.md §8.2）。
//!
//! 用户排除列表（`AppConfig.exclusions.{paths,publishers,key_patterns}`）与内置保护表
//! 叠加生效：命中任意一项即 `locked = true`（DATA-MODEL §3.4）。内置保护表不可被用户解除，
//! 本模块只做「追加排除」的匹配。

use crate::search::normalize::normalize_name;

use super::safe::{SafePath, SafeRegKey};

/// 风险分级规则 ID（docs/DATA-MODEL.md §3.3，首个命中即终止）。
pub mod rule_id {
    /// 命中受保护路径/注册表分支/用户排除列表。
    pub const RISK_PROTECTED_HIT: &str = "risk.protected-hit";
    /// 服务/驱动/系统路径计划任务、系统级 COM、`UserChoice` 键。
    pub const RISK_SYSTEM_TIER: &str = "risk.system-tier";
    /// 共享目录或模糊（子序列）命中。
    pub const RISK_SHARED_OR_FUZZY: &str = "risk.shared-or-fuzzy";
    /// 追踪记录精确命中（`origin == traced` && `resolved`）。
    pub const RISK_TRACED_EXACT: &str = "risk.traced-exact";
    /// 位于目标安装目录子树内且名称/发布者精确匹配。
    pub const RISK_INSTALL_PATH_EXACT: &str = "risk.install-path-exact";
    /// 其余启发式命中。
    pub const RISK_HEURISTIC_OTHER: &str = "risk.heuristic-other";
}

/// 用户排除列表（已归一化，供纯判定使用）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExclusionRules {
    /// 路径排除项（比较键：小写、`\` 分隔、去尾分隔符）。
    paths: Vec<String>,
    /// 发布者排除项（`normalize_name` 结果）。
    publishers: Vec<String>,
    /// 注册表键排除模式（小写通配模式，`*` 匹配任意串）。
    key_patterns: Vec<String>,
}

impl ExclusionRules {
    /// 由配置的原始字符串列表构造（未填写的项忽略空串）。
    #[must_use]
    pub fn new(paths: &[String], publishers: &[String], key_patterns: &[String]) -> Self {
        let norm_paths = paths
            .iter()
            .filter(|p| !p.trim().is_empty())
            .map(|p| {
                SafePath::new(p)
                    .map_or_else(|_| p.trim().to_lowercase(), |s| s.compare_key().to_string())
            })
            .collect();
        let norm_publishers = publishers
            .iter()
            .map(|p| normalize_name(p))
            .filter(|p| !p.is_empty())
            .collect();
        let norm_keys = key_patterns
            .iter()
            .map(|k| k.trim().to_lowercase().replace('/', "\\"))
            .filter(|k| !k.is_empty())
            .collect();
        Self {
            paths: norm_paths,
            publishers: norm_publishers,
            key_patterns: norm_keys,
        }
    }

    /// 是否没有任何排除项。
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty() && self.publishers.is_empty() && self.key_patterns.is_empty()
    }

    /// 路径是否命中用户排除项（等于或位于排除目录子树内）。
    #[must_use]
    pub fn matches_path(&self, path: &SafePath) -> bool {
        let key = path.compare_key();
        self.paths.iter().any(|p| {
            key == *p
                || key
                    .strip_prefix(p.as_str())
                    .is_some_and(|r| r.starts_with('\\'))
        })
    }

    /// 注册表键是否命中用户排除模式（通配匹配整个键路径）。
    #[must_use]
    pub fn matches_registry(&self, key: &SafeRegKey) -> bool {
        let target = key.compare_key();
        self.key_patterns.iter().any(|pat| glob_match(pat, target))
    }

    /// 发布者是否命中用户排除项（归一化后精确匹配）。
    #[must_use]
    pub fn matches_publisher(&self, publisher: &str) -> bool {
        let norm = normalize_name(publisher);
        !norm.is_empty() && self.publishers.contains(&norm)
    }
}

/// 简单通配匹配：`*` 匹配任意长度字符，`?` 匹配单个字符；其余字符精确匹配（区分大小写，
/// 调用方已统一小写）。迭代实现，避免指数回溯。
fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            pi += 1;
            mark = ti;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::{glob_match, ExclusionRules};

    #[test]
    fn glob_matches_star_and_question_mark() {
        assert!(glob_match(
            "hklm\\software\\acme*",
            "hklm\\software\\acme tools"
        ));
        assert!(glob_match(
            "hklm\\*\\uninstall\\?",
            "hklm\\software\\uninstall\\x"
        ));
        assert!(!glob_match("hklm\\software\\acme*", "hkcu\\software\\acme"));
        assert!(glob_match("*", "anything"));
        assert!(glob_match("abc", "abc"));
        assert!(!glob_match("abc", "abcd"));
    }

    #[test]
    fn exclusions_match_paths_subtree_and_publishers() {
        let rules = ExclusionRules::new(
            &["D:\\Keep".to_string()],
            &["Acme  Corp".to_string()],
            &["HKCU\\Software\\Shared*".to_string()],
        );
        let inside = super::SafePath::new("D:\\Keep\\sub\\file.dll").unwrap();
        let outside = super::SafePath::new("D:\\Other\\file.dll").unwrap();
        assert!(rules.matches_path(&inside));
        assert!(!rules.matches_path(&outside));
        assert!(rules.matches_publisher("acme corp"));
        assert!(!rules.matches_publisher("acme"));
    }

    #[test]
    fn empty_exclusions_are_detected() {
        let rules = ExclusionRules::new(&[], &["  ".to_string()], &["".to_string()]);
        assert!(rules.is_empty());
    }
}
