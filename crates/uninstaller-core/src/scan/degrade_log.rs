// crates/uninstaller-core/src/scan/degrade_log.rs v0.1.0
//! 扫描降级的日志出口（`scan.*` 稳定错误码可在日志中检索）与单条隔离并入。
//!
//! 从 `pipeline.rs` 拆出，保持单文件 ≤200 行红线；对外仍经
//! `scan::pipeline::warn_degradation` 路径可用（`pipeline` 转发导出）。

use crate::errors::ErrorCode;
use crate::provider::records::Timestamp;

use super::ScanDegradation;

/// 统一输出 `scan.*` Warn 日志（稳定错误码可在日志中检索）。
pub fn warn_degradation(code: ErrorCode, target: &str, message: &str) {
    tracing::warn!(
        code = code.stable,
        target = target,
        message = message,
        "扫描降级"
    );
}

/// 把单条隔离产生的降级逐条记 Warn 并并入扫描结果（TC-DB-007）。
pub fn log_isolated(dest: &mut Vec<ScanDegradation>, isolated: Vec<ScanDegradation>) {
    for item in isolated {
        warn_degradation(item.code, &item.target, &item.message);
        dest.push(item);
    }
}

/// 供单元测试复用的时间参数别名。
pub type ScanTimestamp = Timestamp;
