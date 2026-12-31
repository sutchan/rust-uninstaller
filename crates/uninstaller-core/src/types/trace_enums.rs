// crates/uninstaller-core/src/types/trace_enums.rs v0.1.0
//! 追踪相关枚举（docs/DATA-MODEL.md §2.6）。

use serde::{Deserialize, Serialize};

/// 追踪提供者类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceProviderKind {
    /// Win8+ 现代 ETW 提供者（Kernel-File / Kernel-Registry）。
    EtwModern,
    /// Win7 `NT Kernel Logger` 独占会话。
    EtwNtKernelLogger,
    /// P3 minifilter 增强。
    Minifilter,
}

/// 会话状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceSessionStatus {
    /// 进行中。
    Running,
    /// 正常结束。
    Closed,
    /// 异常中止。
    Aborted,
}

/// 降级原因（可多条累积）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DegradeReason {
    /// 旧系统事件字段缺失。
    IncompleteFields,
    /// `NT Kernel Logger` 会话被占用。
    SessionOccupied,
    /// minifilter 未签名/未安装。
    DriverUnavailable,
    /// 系统策略禁用 ETW。
    PolicyDisabled,
    /// 部分事件无法还原路径。
    PartialPath,
    /// 访问被拒绝。
    AccessDenied,
}

/// 追踪事件操作。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceOp {
    /// 创建。
    Create,
    /// 写入/修改。
    Write,
    /// 重命名。
    Rename,
    /// 删除。
    Delete,
}

/// 追踪事件目标类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceTarget {
    /// 文件。
    File,
    /// 目录。
    Directory,
    /// 注册表键。
    RegistryKey,
    /// 注册表值。
    RegistryValue,
}

/// 事件所属进程角色。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceRole {
    /// 根安装器进程。
    RootInstaller,
    /// 嵌套安装器子进程。
    ChildInstaller,
    /// 服务宿主进程（`svchost`/`services` 等）。
    ServiceHost,
    /// 其他（如系统守护进程写入）。
    Other,
}
