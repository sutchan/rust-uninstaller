// crates/uninstaller-core/src/scan/isolate.rs v0.1.0
//! 单条隔离（TC-DB-007、AC-01-4）：单条条目处理中的 panic 只影响该项。
//!
//! 双保险口径：正常错误走 `Result`（调用方已有 `Result` 通道），
//! 意料外的 panic 由本模块 `catch_unwind` 兜住，转成一条 `scan.item_isolated`
//! 降级记录后继续处理其余条目，扫描完成率仍为 100%。

use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::errors::codes::SCAN_ITEM_ISOLATED;

use super::ScanDegradation;

/// 执行单条条目的处理：正常返回 `Ok(T)`，panic 转 `Err(单行说明)`。
///
/// `AssertUnwindSafe` 是刻意的：条目处理只读输入并返回新值，panic 后不沿用
/// 任何被污染的中途状态（该项整体丢弃）。
pub fn isolate<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(panic_message)
}

/// panic payload → 单行说明（非文本 payload 记 `<非文本 payload>`）。
#[must_use]
pub fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "<非文本 payload>".to_string()
    }
}

/// 把一次已隔离的 panic 记成降级记录（Warn 日志 + 降级计数）。
#[must_use]
pub fn degradation(target: &str, message: &str) -> ScanDegradation {
    ScanDegradation {
        code: SCAN_ITEM_ISOLATED,
        target: target.to_string(),
        message: format!("单条条目已隔离: {message}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{degradation, isolate, panic_message};
    use crate::errors::codes::SCAN_ITEM_ISOLATED;

    #[test]
    fn isolate_returns_value_and_converts_panic_to_message() {
        assert_eq!(isolate(|| 7), Ok(7));
        let err =
            isolate(|| -> u8 { panic!("坏键 {x}", x = 42) }).expect_err("panic 应被隔离成 Err");
        assert!(err.contains("坏键 42"), "实际: {err}");
    }

    #[test]
    fn non_text_payload_is_reported_without_panicking() {
        let payload: Box<dyn std::any::Any + Send> = Box::new(7u8);
        assert_eq!(panic_message(payload), "<非文本 payload>");
        let code = degradation("HKLM\\...\\Bad", "boom").code;
        assert_eq!(code, SCAN_ITEM_ISOLATED);
    }

    /// 隔离通路不应误伤正常条目：两条合法记录全部保留、无降级记录。
    #[test]
    fn guarded_merge_keeps_good_records_without_degradation() {
        use crate::types::group::AppSourceKind;
        let records = vec![
            super::super::tests::record("甲", "P", AppSourceKind::RegistryUninstall64, "k1"),
            super::super::tests::record("乙", "P", AppSourceKind::RegistryUninstall64, "k2"),
        ];
        let (apps, degradations) =
            super::super::dedup::merge_records_isolated(&records, &Default::default());
        assert_eq!(apps.len(), 2);
        assert!(degradations.is_empty(), "正常记录不应产生隔离降级");
    }
}
