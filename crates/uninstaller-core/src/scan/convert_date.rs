// crates/uninstaller-core/src/scan/convert_date.rs v0.1.0
//! 安装日期解析、卸载命令摘要与空串归一化（纯函数，无 I/O）。

/// 解析 `InstallDate`（`YYYYMMDD`）为 UTC Unix 秒；非法值返回 `None`。
#[must_use]
pub fn parse_install_date(raw: &str) -> Option<i64> {
    let s = raw.trim();
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year = i32::from(s[0..4].parse::<u16>().ok()?);
    let month = u32::from(s[4..6].parse::<u8>().ok()?);
    let day = u32::from(s[6..8].parse::<u8>().ok()?);
    if !(1..=12).contains(&month) {
        return None;
    }
    // 校验月内天数（含闰年 2 月），避免 `20260231` 一类不存在的日期被接受
    if day == 0 || day > days_in_month(year, month) {
        return None;
    }
    let days_from_civil = days_from_civil(year, month, day)?;
    Some(days_from_civil.saturating_mul(86_400))
}

/// 指定年月的最大天数（公历，含闰年规则）。
fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// 闰年判定（能被 4 整除且不能被 100 整除，或能被 400 整除）。
fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Howard Hinnant 的公历日数算法（UTC，无外部依赖）。
fn days_from_civil(year: i32, month: u32, day: u32) -> Option<i64> {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = i64::from(month);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// 仅保留可执行文件名与 MSI GUID 参数，避免泄漏完整命令行。
#[must_use]
pub fn sanitize_command(cmd: &str) -> Option<String> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (head, guid) = trimmed
        .split_once(" /x")
        .map_or((trimmed, ""), |(h, tail)| {
            (h, tail.split_whitespace().next().unwrap_or(""))
        });
    let exe = head.trim_start_matches('"').trim();
    let name = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
    let name = name.split_whitespace().next().unwrap_or("uninstaller");
    if !guid.is_empty() {
        return Some(format!("{name} /x {guid}"));
    }
    Some(name.to_string())
}

/// 空串归一化为 `None`。
#[must_use]
pub fn non_empty(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}
