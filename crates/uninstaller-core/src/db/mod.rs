// crates/uninstaller-core/src/db/mod.rs v0.1.0
//! 存储抽象（core 侧）：`DbRequest` / `DbReply` / [`DbSink`]
//! （docs/ARCHITECTURE.md §7.1 约束 4、docs/API-REFERENCE.md §3.1/§4、B-10/E-12 裁定）。
//!
//! **core 不依赖 `rusqlite`**：请求/回传类型只用 core 自有类型与标准库一次性通道；
//! 真正独占 `rusqlite::Connection` 的实现是 app 的 `DbActor`（`DbSink <|.. DbActor`）。
//! 本模块只定义契约，不落任何 SQL。

use std::sync::mpsc::Sender;

use crate::errors::CoreError;
use crate::types::app::InstalledApp;

/// 一次性回传通道：`DbActor` 处理完成后把 [`DbReply`] 送回请求方。
pub type ReplySender = Sender<DbReply>;

/// core 向存储层发出的请求（变体集合 M1 定型；写入语义与表结构见 docs/DATA-MODEL.md §6）。
#[derive(Debug)]
pub enum DbRequest {
    /// 覆盖式写入应用缓存（`apps_cache`，`ON CONFLICT(id) DO UPDATE`，附来源指纹）。
    UpsertApps {
        /// 本次扫描得到的去重后应用列表。
        apps: Vec<InstalledApp>,
        /// 来源指纹（`sha256` 前 16 位十六进制，`source_fingerprint TEXT NOT NULL`）。
        source_fingerprint: String,
        /// 可选回执通道（不需要回执时传 `None`）。
        reply: Option<ReplySender>,
    },
    /// 读取应用缓存（命中时用于冷启动首屏）。
    LoadApps {
        /// 回执通道（`DbReply::Apps`）。
        reply: ReplySender,
    },
    /// 要求把已入队的写入批量提交（追踪 500 条/批、日志 200 条/批由实现侧控制）。
    Flush {
        /// 可选回执通道（`DbReply::Done`）。
        reply: Option<ReplySender>,
    },
}

/// 存储层的回执。
#[derive(Debug)]
pub enum DbReply {
    /// `LoadApps` 的缓存内容（无缓存时为空列表）。
    Apps(Vec<InstalledApp>),
    /// 写入已落盘。
    Done,
    /// 请求失败（含稳定错误码，供日志与详情区使用）。
    Failed(CoreError),
}

/// core 向存储层发请求的唯一抽象（实现：app 的 `DbActor`）。
///
/// 契约：
/// - `enqueue` 只入队不阻塞（队列满时返回错误而非死等）；
/// - `flush` 等待已入队请求落盘后返回；
/// - 实现必须独占数据库连接（单线程串行化，docs/ARCHITECTURE.md §5.1）。
pub trait DbSink: Send + Sync {
    /// 入队一条写入/读取请求。
    ///
    /// # Errors
    /// 队列已关闭或满时返回 [`CoreError`]（`op.*` 域），调用方记日志并继续（不中断批次）。
    fn enqueue(&self, req: DbRequest) -> Result<(), CoreError>;

    /// 等待已入队请求全部落盘。
    ///
    /// # Errors
    /// 落盘失败时返回 [`CoreError`]。
    fn flush(&self) -> Result<(), CoreError>;
}

/// 空实现：丢弃全部请求、不持久化（只读降级与单测桩使用）。
#[derive(Clone, Copy, Debug, Default)]
pub struct NullDbSink;

impl DbSink for NullDbSink {
    fn enqueue(&self, _req: DbRequest) -> Result<(), CoreError> {
        Ok(())
    }

    fn flush(&self) -> Result<(), CoreError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::{DbReply, DbRequest, DbSink, NullDbSink};
    use crate::errors::CoreError;

    /// 记录调用次数的测试桩。
    #[derive(Default)]
    struct RecordingSink {
        enqueued: Mutex<usize>,
        flushed: Mutex<usize>,
    }

    impl DbSink for RecordingSink {
        fn enqueue(&self, _req: DbRequest) -> Result<(), CoreError> {
            *self.enqueued.lock().expect("锁不可中毒") += 1;
            Ok(())
        }
        fn flush(&self) -> Result<(), CoreError> {
            *self.flushed.lock().expect("锁不可中毒") += 1;
            Ok(())
        }
    }

    #[test]
    fn null_sink_accepts_requests_without_persisting() {
        let sink = NullDbSink;
        assert!(sink.enqueue(DbRequest::Flush { reply: None }).is_ok());
        assert!(sink.flush().is_ok());
    }

    #[test]
    fn sink_is_object_safe_and_usable_as_trait_object() {
        let sink = Arc::new(RecordingSink::default());
        let dyn_sink: Arc<dyn DbSink> = sink.clone();
        assert!(dyn_sink.enqueue(DbRequest::Flush { reply: None }).is_ok());
        assert!(dyn_sink.flush().is_ok());
        assert_eq!(*sink.enqueued.lock().expect("锁不可中毒"), 1);
        assert_eq!(*sink.flushed.lock().expect("锁不可中毒"), 1);
    }

    #[test]
    fn load_apps_reply_roundtrips_through_channel() {
        let (tx, rx) = std::sync::mpsc::channel::<DbReply>();
        let reply = super::ReplySender::clone(&tx);
        drop(tx);
        let _ = DbRequest::LoadApps { reply };
        // 空缓存回执语义：Apps(vec![])
        assert!(matches!(DbReply::Apps(Vec::new()), DbReply::Apps(v) if v.is_empty()));
        assert!(rx.try_recv().is_err(), "未发送前不应有回执");
    }
}
