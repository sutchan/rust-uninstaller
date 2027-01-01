// crates/uninstaller-platform/src/icons/mod.rs v0.1.1
//! 图标提取与缓存目录（docs/ARCHITECTURE.md §6.1、PRD FR-01 规则 5、R-07）。
//!
//! 优先解码 `.png`/`.ico` 图片文件（纯 Rust），其余走 `SHGetFileInfoW`/`ExtractIconExW`
//! 与 GDI 转 RGBA8；失败记 `scan.icon_failed` 并返回 `None`（回退分组默认图标）。

pub mod gdi;

use std::path::{Path, PathBuf};

use uninstaller_core::provider::records::{IconData, IconSpec};
use uninstaller_core::search::dedup::icon_cache_key;
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::UI::Shell::{
    ExtractIconExW, SHGetFileInfoW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES,
};
use windows_core::HSTRING;

use crate::win::to_wide;

/// 图标缓存目录（位于数据根下，不硬编码系统路径）。
#[must_use]
pub fn cache_dir(data_root: &Path) -> PathBuf {
    data_root.join("icons")
}

/// 按规格提取图标；失败返回 `None` 并记 `scan.icon_failed`。
#[must_use]
pub fn extract_icon(spec: &IconSpec) -> Option<IconData> {
    let key = icon_cache_key(&spec.source_type, &spec.source_path, spec.index, spec.size);
    let size = spec.size.clamp(16, 256);
    match extract_rgba(spec, size) {
        Some((width, height, rgba)) => Some(IconData {
            cache_key: key,
            width,
            height,
            rgba,
        }),
        None => {
            tracing::warn!(
                code = uninstaller_core::errors::codes::SCAN_ICON_FAILED.stable,
                source = %spec.source_path,
                size = spec.size,
                "图标提取失败，回退默认图标"
            );
            None
        }
    }
}

/// `DisplayIcon` 形式 `path,index` / `path,-index` 拆分。
fn split_icon_spec(source_path: &str) -> (&str, i32) {
    if let Some((path, idx)) = source_path.rsplit_once(',') {
        if let Ok(parsed) = idx.trim().parse::<i32>() {
            return (path.trim(), parsed);
        }
    }
    (source_path.trim(), 0)
}

/// 统一提取入口：图片文件用 `image` 解码，其余用 Shell/GDI。
fn extract_rgba(spec: &IconSpec, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    let (raw_path, suffix_index) = split_icon_spec(&spec.source_path);
    let ext = Path::new(raw_path)
        .extension()
        .and_then(|e| e.to_str())
        .map_or_else(String::new, |e| e.to_ascii_lowercase());
    if matches!(ext.as_str(), "png" | "ico") {
        return decode_image_file(Path::new(raw_path), size);
    }
    let index = if spec.index == 0 {
        -suffix_index
    } else {
        spec.index
    };
    if matches!(ext.as_str(), "dll" | "exe" | "ico") && index != 0 {
        let wide = to_wide(raw_path);
        let mut hicon = windows::Win32::UI::WindowsAndMessaging::HICON::default();
        // SAFETY: wide 为 NUL 结尾 UTF-16 路径；hicon 为可写单句柄输出
        let count = unsafe {
            ExtractIconExW(
                windows_core::PCWSTR::from_raw(wide.as_ptr()),
                index,
                None,
                Some(&mut hicon),
                1,
            )
        };
        if count > 0 && !hicon.is_invalid() {
            let result = gdi::icon_to_rgba(hicon, size);
            // SAFETY: hicon 由 ExtractIconExW 返回且本函数独占其所有权
            let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::DestroyIcon(hicon) };
            return result;
        }
    }
    let path = HSTRING::from(raw_path);
    let mut info = windows::Win32::UI::Shell::SHFILEINFOW::default();
    // SAFETY: path 为合法 HSTRING；info 为可写 SHFILEINFOW，大小按结构体字节数传入
    let ok = unsafe {
        SHGetFileInfoW(
            &path,
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut info),
            std::mem::size_of::<windows::Win32::UI::Shell::SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON | SHGFI_USEFILEATTRIBUTES,
        )
    };
    // SHFILEINFOW 在 32 位目标是 packed 结构体：先按值复制到局部变量，避免创建未对齐引用（E0793）。
    let h_icon = info.hIcon;
    if ok == 0 || h_icon.is_invalid() {
        return None;
    }
    let result = gdi::icon_to_rgba(h_icon, size);
    // SAFETY: hIcon 由 SHGetFileInfoW 返回且本函数独占其所有权
    let _ = unsafe { windows::Win32::UI::WindowsAndMessaging::DestroyIcon(h_icon) };
    result
}

/// 用 `image` crate 解码 PNG/ICO 并缩放为 RGBA8。
fn decode_image_file(path: &Path, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::open(path).ok()?;
    let resized = img.resize_exact(size, size, image::imageops::FilterType::Triangle);
    let rgba = resized.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some((w, h, rgba.into_raw()))
}
