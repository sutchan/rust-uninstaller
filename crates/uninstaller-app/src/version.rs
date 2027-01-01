// crates/uninstaller-app/src/version.rs v0.1.1
//! 编译期注入的版本与 build 号（`crates/uninstaller-app/build.rs`，只注入不回写仓库文件）。

/// 语义版本号（`VERSION` 文件的值由构建脚本注入）。
pub const APP_VERSION: &str = env!("APP_VERSION");
/// 构建编号：`yymmddhhmm` 十位数字。
pub const APP_BUILD_ID: &str = env!("APP_BUILD_ID");

/// 页脚版本文本：`V<语义版本>· build <10 位编号>`（`docs/ARCHITECTURE.md` 页脚规范）。
#[must_use]
pub fn footer_text() -> String {
    format!("V{APP_VERSION}\u{00B7} build {APP_BUILD_ID}")
}

/// 窗口标题：应用名 + 版本（不含 build 号，build 只出现在页脚）。
#[must_use]
pub fn window_title() -> String {
    format!("rust-uninstaller {APP_VERSION}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_follows_version_build_format() {
        assert_eq!(
            footer_text(),
            format!("V{APP_VERSION}\u{00B7} build {APP_BUILD_ID}")
        );
        assert_eq!(APP_BUILD_ID.len(), 10, "build 号应为 yymmddhhmm 十位数字");
        assert!(APP_BUILD_ID.bytes().all(|b| b.is_ascii_digit()));
    }
}
