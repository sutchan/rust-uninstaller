// crates/uninstaller-app/src/state/bg_scan.rs v0.1.0
//! 后台扫描（T16 / TC-PERF-001）：把首次全量枚举移出 UI 线程。
//!
//! 首帧不再阻塞扫描：缓存命中时先画缓存行，扫描在工作线程完成后由 UI 轮询取回；
//! 未命中缓存时窗口先出空列表 + 「扫描中」，扫描完成再替换（AC-01-4 仍由
//! `ScanOutcome.completed` 表达，降级不中断）。

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;
use std::time::Instant;

use uninstaller_core::types::config::AppConfig;

use super::scan_bridge::{scan, ScanOutcome};

/// 一次后台扫描的句柄。
pub struct BgScan {
    rx: Receiver<ScanOutcome>,
    started: Instant,
}

impl BgScan {
    /// 起工作线程执行一次全量扫描（配置快照，扫描期间 UI 改配置不回溯本次）。
    #[must_use]
    pub fn start(config: AppConfig) -> Self {
        let (tx, rx) = channel();
        let _ = thread::Builder::new()
            .name("ru-scan".to_string())
            .spawn(move || {
                let started = Instant::now();
                // 任务级 panic 兜底（TC-DB-007）：转失败摘要发给 UI，线程不带着退出码崩掉。
                let outcome = match uninstaller_core::scan::isolate::isolate(|| scan(&config)) {
                    Ok(outcome) => outcome,
                    Err(message) => {
                        tracing::error!(message, "扫描任务异常，已转失败摘要");
                        ScanOutcome::from_panic(&message, started.elapsed().as_secs_f64() * 1000.0)
                    }
                };
                let _ = tx.send(outcome);
            });
        Self {
            rx,
            started: Instant::now(),
        }
    }

    /// 非阻塞取结果：已完成返回 `Some`，未完成返回 `None`。
    #[must_use]
    pub fn poll(&self) -> Option<ScanOutcome> {
        match self.rx.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => None,
        }
    }

    /// 已等待时长（毫秒，供性能记录）。
    #[must_use]
    pub fn elapsed_ms(&self) -> f64 {
        self.started.elapsed().as_secs_f64() * 1000.0
    }
}

#[cfg(test)]
mod tests {
    use super::BgScan;
    use uninstaller_core::types::config::AppConfig;

    /// 后台扫描必须真的返回结果，且不阻塞调用方（`poll` 立即返回）。
    #[test]
    fn background_scan_delivers_outcome_without_blocking() {
        let scan = BgScan::start(AppConfig::default());
        assert!(scan.poll().is_none(), "扫描不可能在启动瞬间完成");
        let mut outcome = None;
        for _ in 0..1_200 {
            if let Some(value) = scan.poll() {
                outcome = Some(value);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let outcome = outcome.expect("60 秒内应完成一次全量扫描");
        assert!(outcome.completed, "扫描必须完成（AC-01-4）");
        assert!(outcome.total_raw > 0, "真实注册表应至少有 1 条记录");
        assert!(scan.elapsed_ms() > 0.0);
    }
}
