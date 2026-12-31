// crates/uninstaller-core/src/policy/safe/mod.rs v0.1.0
//! `SafePath` / `SafeRegKey`：纯词法新类型（E-11 / B-05 / N-07 裁定）。
//!
//! 构造即完成**词法**规范化与词法层拒绝，**不做 I/O**（`GetFinalPathNameByHandleW`
//! 与重解析点逐级校验由 platform 执行端在每次写前完成，见 `docs/ARCHITECTURE.md` §8）。
//! `ProtectedOps` 的入参只能是这两个类型，不暴露拼接路径的入口。

pub mod key;
pub mod path;

pub use key::SafeRegKey;
pub use path::SafePath;

#[cfg(test)]
mod tests;
