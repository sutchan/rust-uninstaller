// crates/uninstaller-platform/src/db/sink.rs v0.1.0
//! `DbSink` 适配：把 core 的请求枚举分派到 [`super::SqliteStore`] 的读写方法。

use uninstaller_core::db::{DbReply, DbRequest, DbSink, ReplySender};
use uninstaller_core::errors::CoreError;

use super::SqliteStore;

impl DbSink for SqliteStore {
    fn enqueue(&self, req: DbRequest) -> Result<(), CoreError> {
        // 先克隆回执通道，保证失败时也能回传 DbReply::Failed
        let reply: Option<ReplySender> = match &req {
            DbRequest::UpsertApps { reply, .. } | DbRequest::Flush { reply } => reply.clone(),
            DbRequest::LoadApps { reply } => Some(reply.clone()),
        };
        let result = match req {
            DbRequest::UpsertApps {
                apps,
                source_fingerprint,
                ..
            } => self
                .upsert_apps(&apps, &source_fingerprint)
                .map(|()| send_reply(&reply, DbReply::Done)),
            DbRequest::LoadApps { .. } => self
                .load_apps()
                .map(|apps| send_reply(&reply, DbReply::Apps(apps))),
            DbRequest::Flush { .. } => {
                send_reply(&reply, DbReply::Done);
                Ok(())
            }
        };
        if let Err(err) = &result {
            send_reply(&reply, DbReply::Failed(err.clone()));
        }
        result
    }

    fn flush(&self) -> Result<(), CoreError> {
        Ok(())
    }
}

fn send_reply(reply: &Option<ReplySender>, msg: DbReply) {
    if let Some(tx) = reply {
        let _ = tx.send(msg);
    }
}
