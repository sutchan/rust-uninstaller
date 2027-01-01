// crates/uninstaller-platform/src/gl.rs v0.1.0
//! OpenGL 版本判定（T15，`docs/UI-UX-SPEC.md` §5.1 的「渲染不可用」行 / `docs/RISKS.md` R-13）。
//!
//! 只做纯逻辑：解析 `GL_VERSION` 字符串并判断是否满足 **≥ 2.0**；取上下文的动作留在 app 层
//! （eframe 已提供 `glow` 上下文，无需再建 wgl 窗口）。

/// 支持的最低 OpenGL 主版本。
pub const MIN_MAJOR: u32 = 2;

/// 解析 `GL_VERSION` 字符串的主/次版本（`"4.6.0 NVIDIA 512.15"` → `(4, 6)`）。
///
/// 仅取前两段数字；首段非法时返回 `None`（调用方按「无法解析」处理，不静默放过）。
#[must_use]
pub fn parse_gl_version(raw: &str) -> Option<(u32, u32)> {
    let mut parts = raw.split_whitespace().next()?.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts
        .next()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0);
    Some((major, minor))
}

/// 是否满足 `≥ 2.0`（`GL 2.0` 本身可用，`GL 1.x` 不可用）。
#[must_use]
pub fn supports_required(major: u32, _minor: u32) -> bool {
    major >= MIN_MAJOR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vendor_suffixed_versions() {
        assert_eq!(parse_gl_version("4.6.0 NVIDIA 512.15"), Some((4, 6)));
        assert_eq!(parse_gl_version("1.1.0"), Some((1, 1)));
        assert_eq!(parse_gl_version("2.0"), Some((2, 0)));
    }

    #[test]
    fn unparsable_versions_return_none() {
        assert_eq!(parse_gl_version(""), None);
        assert_eq!(parse_gl_version("not a version"), None);
    }

    #[test]
    fn requires_at_least_2_0() {
        assert!(!supports_required(1, 1), "GL 1.1 属不可用（Win7 默认驱动）");
        assert!(supports_required(2, 0));
        assert!(supports_required(4, 6));
    }
}
