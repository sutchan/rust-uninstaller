// crates/uninstaller-platform/src/shell.rs v0.1.0
//! 跳转与提权（T13）：URL / 目录 / 注册表定位与 `runas` 重启。
//!
//! 全部动作经 `ShellExecuteW` 完成，避免拼接 `cmd /c`（防命令注入）。
//! 纯逻辑（URL 方案校验、注册表显示路径、括号参数拼装）单独成函数并带单测，
//! Win32 侧只保留一次调用（`docs/ARCHITECTURE.md` §9.7 的错误码映射沿用 `map_win32_error`）。

use std::path::Path;

use uninstaller_core::errors::{CoreError, ErrorCode};
use windows::core::PCWSTR;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// `ShellExecuteW` 返回值 ≤ 32 即为失败码（`SE_ERR_*`）。
const SE_ERR_FNF: isize = 2;
const SE_ERR_ACCESSDENIED: isize = 5;
const SE_ERR_SHARE: isize = 26;

/// 只允许 `http`/`https`（`docs/PRD.md` AC-03-2）。
#[must_use]
pub fn is_allowed_url(url: &str) -> bool {
    let trimmed = url.trim().to_ascii_lowercase();
    trimmed.starts_with("http://") || trimmed.starts_with("https://")
}

/// 注册表显示路径：`regedit.exe` 接受 `Computer\HKEY_...` 形式。
#[must_use]
pub fn registry_display_path(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.to_ascii_uppercase().starts_with("COMPUTER\\") {
        return trimmed.to_string();
    }
    format!("Computer\\{}", trimmed.trim_start_matches('\\'))
}

/// Google 搜索 URL（默认浏览器打开；查询串只做最小百分号编码）。
#[must_use]
pub fn google_query_url(query: &str) -> String {
    let mut encoded = String::with_capacity(query.len());
    for ch in query.chars() {
        match ch {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => encoded.push(ch),
            ' ' => encoded.push('+'),
            other => {
                let mut buf = [0u8; 4];
                for byte in other.encode_utf8(&mut buf).bytes() {
                    encoded.push('%');
                    encoded.push_str(&format!("{byte:02X}"));
                }
            }
        }
    }
    format!("https://www.google.com/search?q={encoded}")
}

/// 打开 URL（仅 `http`/`https`）。
pub fn open_url(url: &str) -> Result<(), CoreError> {
    if !is_allowed_url(url) {
        return Err(err(ErrorCode::OP_UNSUPPORTED_OS, "shell.url_scheme", url));
    }
    shell_exec("open", url.trim(), "")
}

/// 打开目录；`select` 为真时在资源管理器中选中该路径。
pub fn open_folder(path: &Path, select: bool) -> Result<(), CoreError> {
    let text = path.display().to_string();
    if text.trim().is_empty() {
        return Err(err(ErrorCode::OP_NOT_FOUND, "shell.folder", ""));
    }
    let params = if select {
        format!("/select,\"{text}\"")
    } else {
        format!("\"{text}\"")
    };
    shell_exec("open", "explorer.exe", &params)
}

/// 在注册表编辑器中定位到指定键。
pub fn open_registry(key: &str) -> Result<(), CoreError> {
    let display = registry_display_path(key);
    if display.is_empty() {
        return Err(err(ErrorCode::OP_NOT_FOUND, "shell.registry", ""));
    }
    shell_exec("open", "regedit.exe", &format!("\"{display}\""))
}

/// 以管理员身份重启当前程序；用户取消 UAC 时返回 `op.cancelled`（AC-13-3 不静默）。
pub fn relaunch_elevated(exe: &Path, args: &[String]) -> Result<(), CoreError> {
    let text = exe.display().to_string();
    let params = args
        .iter()
        .map(|a| format!("\"{a}\""))
        .collect::<Vec<_>>()
        .join(" ");
    shell_exec("runas", &text, &params)
}

/// 统一的 `ShellExecuteW` 调用与失败码映射。
fn shell_exec(verb: &str, file: &str, params: &str) -> Result<(), CoreError> {
    let verb_wide = wide(verb);
    let file_wide = wide(file);
    let params_wide = wide(params);
    let params_ptr = if params.is_empty() {
        PCWSTR::null()
    } else {
        PCWSTR(params_wide.as_ptr())
    };
    // SAFETY: 三个宽字符串缓冲在本调用期间存活，`ShellExecuteW` 只在调用内读取，不保留指针。
    let rc = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb_wide.as_ptr()),
            PCWSTR(file_wide.as_ptr()),
            params_ptr,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = rc.0 as isize;
    if code > 32 {
        return Ok(());
    }
    let error = match code {
        SE_ERR_ACCESSDENIED if verb.eq_ignore_ascii_case("runas") => ErrorCode::OP_CANCELLED,
        SE_ERR_ACCESSDENIED => ErrorCode::OP_ACCESS_DENIED,
        SE_ERR_FNF => ErrorCode::OP_NOT_FOUND,
        SE_ERR_SHARE => ErrorCode::OP_SHARING_VIOLATION,
        other => ErrorCode::new("op.error", u32::try_from(other).unwrap_or(0)),
    };
    Err(err(error, "shell.exec", file))
}

/// 构造以 NUL 结尾的 UTF-16 缓冲。
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// 组装带稳定错误码的 `CoreError`。
fn err(code: ErrorCode, op: &'static str, target: &str) -> CoreError {
    CoreError::new(
        code,
        op,
        target.to_string(),
        "error.shell.action_failed",
        format!("{op} 失败：{target}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_http_and_https_are_allowed() {
        assert!(is_allowed_url("https://example.com"));
        assert!(is_allowed_url(" HTTP://Example.COM/x "));
        assert!(!is_allowed_url("file:///C:/Windows"));
        assert!(!is_allowed_url("javascript:alert(1)"));
        assert!(!is_allowed_url(""));
    }

    #[test]
    fn registry_display_path_prefixes_computer_once() {
        assert_eq!(
            registry_display_path("HKEY_LOCAL_MACHINE\\SOFTWARE\\Foo"),
            "Computer\\HKEY_LOCAL_MACHINE\\SOFTWARE\\Foo"
        );
        assert_eq!(
            registry_display_path("computer\\HKEY_CURRENT_USER\\Software"),
            "computer\\HKEY_CURRENT_USER\\Software"
        );
        assert_eq!(registry_display_path(""), "");
    }

    #[test]
    fn google_query_url_encodes_non_ascii_and_keeps_ascii() {
        assert_eq!(
            google_query_url("7-Zip 26"),
            "https://www.google.com/search?q=7-Zip+26"
        );
        let chinese = google_query_url("兼容包");
        assert!(chinese.contains("%E5%85%BC"), "{chinese}");
        assert!(!chinese.contains(' '), "{chinese}");
    }
}
