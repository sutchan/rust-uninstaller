// crates/uninstaller-platform/src/win/mod.rs v0.1.0
//! Win32 薄封装：UTF-16 转换与错误码映射（唯一允许调用 Win32 的 crate）。

/// 把字符串转换为 NUL 结尾的 UTF-16 缓冲区。
#[must_use]
pub fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

/// 把 NUL 结尾的 UTF-16 原始指针转为 `String`（空指针返回空串）。
///
/// # Safety
/// `ptr` 必须指向有效的 NUL 结尾 UTF-16 缓冲区，且在本次调用期间保持有效。
#[must_use]
pub unsafe fn from_wide_ptr(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    // SAFETY: 调用方保证 ptr 为有效 NUL 结尾 UTF-16 串；逐元素读取直至 NUL
    while unsafe { *ptr.add(len) } != 0 {
        len = len.saturating_add(1);
        if len > 32_768 {
            return String::new();
        }
    }
    // SAFETY: len 为 NUL 前的有效元素数，构成合法 UTF-16 切片
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    String::from_utf16_lossy(slice)
}

/// 把定长 UTF-16 缓冲区（可能含尾部 NUL）转为 `String`。
#[must_use]
pub fn from_wide_buf(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// 把 `io::Error` 的原始码映射到稳定错误码描述。
#[must_use]
pub fn io_error_tag(err: &std::io::Error) -> String {
    err.raw_os_error()
        .map_or_else(|| err.to_string(), |code| format!("win32={code}"))
}

/// 合并两个路径片段为 Windows 反斜杠分隔字符串。
#[must_use]
pub fn join_reg_path(base: &str, leaf: &str) -> String {
    format!(
        "{}\\{}",
        base.trim_end_matches('\\'),
        leaf.trim_start_matches('\\')
    )
}

#[cfg(test)]
mod tests {
    use super::{from_wide_buf, join_reg_path, to_wide};

    #[test]
    fn wide_roundtrip_handles_unicode_and_nul() {
        let wide = to_wide("中文 App\0tail");
        assert_eq!(from_wide_buf(&wide), "中文 App");
    }

    #[test]
    fn reg_path_join_avoids_double_separator() {
        assert_eq!(
            join_reg_path(r"HKLM\SOFTWARE\Uninstall\", r"\{GUID}"),
            r"HKLM\SOFTWARE\Uninstall\{GUID}"
        );
    }
}
