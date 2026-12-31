// crates/uninstaller-platform/src/icons/gdi.rs v0.1.0
//! `HICON` → RGBA8 位图（GetIconInfo + GetObjectW + GetDIBits；docs/ARCHITECTURE.md §6.1）。

use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, HICON, ICONINFO};

/// 把 `HICON` 转为目标边长的 RGBA8 像素；失败返回 `None`。
///
/// 调用方负责在返回后 `DestroyIcon(hicon)`。
#[must_use]
pub fn icon_to_rgba(hicon: HICON, target_size: u32) -> Option<(u32, u32, Vec<u8>)> {
    let mut info = ICONINFO::default();
    // SAFETY: hicon 为有效图标句柄，info 为可写 ICONINFO 输出
    unsafe { GetIconInfo(hicon, &mut info) }.ok()?;
    let bitmap = if info.hbmColor.is_invalid() {
        info.hbmMask
    } else {
        info.hbmColor
    };
    let mut bmp = BITMAP::default();
    // SAFETY: bitmap 为有效 HBITMAP；bmp 地址与 BITMAP 大小匹配
    let got = unsafe {
        GetObjectW(
            bitmap.into(),
            i32::try_from(std::mem::size_of::<BITMAP>()).unwrap_or(0),
            Some((&mut bmp as *mut BITMAP).cast()),
        )
    };
    if got <= 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
        cleanup_bitmaps(&info);
        return None;
    }
    // 早退前必须释放 GetIconInfo 分配的位图句柄，否则 hbmColor/hbmMask 泄漏
    let width = match u32::try_from(bmp.bmWidth) {
        Ok(value) => value,
        Err(_) => {
            cleanup_bitmaps(&info);
            return None;
        }
    };
    // 掩码位图高度为彩色图标的 2 倍（AND + XOR 掩码）
    let raw_height = match u32::try_from(bmp.bmHeight) {
        Ok(value) => value,
        Err(_) => {
            cleanup_bitmaps(&info);
            return None;
        }
    };
    let height = if info.hbmColor.is_invalid() {
        raw_height / 2
    } else {
        raw_height
    };
    if height == 0 || width > 256 || height > 256 {
        cleanup_bitmaps(&info);
        return None;
    }
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(std::mem::size_of::<BITMAPINFOHEADER>()).unwrap_or(40),
            biWidth: i32::try_from(width).unwrap_or(0),
            biHeight: -i32::try_from(height).unwrap_or(0), // 顶行优先
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    };
    let mut bgra =
        vec![0u8; usize::try_from(width).unwrap_or(0) * usize::try_from(height).unwrap_or(0) * 4];
    // SAFETY: GetDC(None) 返回屏幕 DC，用于读取 DDB 位图；调用后配对 ReleaseDC
    let screen_dc = unsafe { GetDC(None) };
    // SAFETY: bgra 容量与 width*height*4 一致；bmi 为合法 32bpp BITMAPINFO；screen_dc 为有效 DC
    let rows = unsafe {
        GetDIBits(
            screen_dc,
            bitmap,
            0,
            height,
            Some(bgra.as_mut_ptr().cast()),
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    // SAFETY: screen_dc 由本函数刚获取且尚未释放
    let _ = unsafe { ReleaseDC(None, screen_dc) };
    cleanup_bitmaps(&info);
    if rows <= 0 {
        return None;
    }
    // BGRA → RGBA
    for px in bgra.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
    }
    // 缩放到目标尺寸（最近邻，避免额外 GDI 依赖）
    let (out_w, out_h, rgba) = if width == target_size && height == target_size {
        (width, height, bgra)
    } else {
        resize_nearest(&bgra, width, height, target_size)
    };
    Some((out_w, out_h, rgba))
}

/// 最近邻缩放到 `size × size` RGBA8。
fn resize_nearest(src: &[u8], width: u32, height: u32, size: u32) -> (u32, u32, Vec<u8>) {
    let mut dst =
        vec![0u8; usize::try_from(size).unwrap_or(0) * usize::try_from(size).unwrap_or(0) * 4];
    for y in 0..size {
        let sy = (y * height) / size.max(1);
        for x in 0..size {
            let sx = (x * width) / size.max(1);
            let s = (usize::try_from(sy).unwrap_or(0) * usize::try_from(width).unwrap_or(0)
                + usize::try_from(sx).unwrap_or(0))
                * 4;
            let d = (usize::try_from(y).unwrap_or(0) * usize::try_from(size).unwrap_or(0)
                + usize::try_from(x).unwrap_or(0))
                * 4;
            if s + 4 <= src.len() && d + 4 <= dst.len() {
                dst[d..d + 4].copy_from_slice(&src[s..s + 4]);
            }
        }
    }
    (size, size, dst)
}

/// 释放 `GetIconInfo` 分配的两个位图句柄。
fn cleanup_bitmaps(info: &ICONINFO) {
    if !info.hbmColor.is_invalid() {
        // SAFETY: hbmColor 由 GetIconInfo 分配，尚未释放
        let _ = unsafe { DeleteObject(info.hbmColor.into()) };
    }
    if !info.hbmMask.is_invalid() {
        // SAFETY: hbmMask 由 GetIconInfo 分配，尚未释放
        let _ = unsafe { DeleteObject(info.hbmMask.into()) };
    }
}
