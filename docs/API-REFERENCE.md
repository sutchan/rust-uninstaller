# 接口参考（API Reference）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/API-REFERENCE.md` |
| 产品版本 | `0.1.0`（修订 1） |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 已交付（设计期参考）：M1 首批源码已落盘（T07/T08），接口仍以本文与 `docs/ARCHITECTURE.md` §7.1 为权威；`cargo doc --workspace --no-deps` 生成的 rustdoc 随 M1 完整实现同步 |
| 责任人 | 高见远（架构师） |
| 读者 | 维护者、未来平台移植实现者、QA（契约/集成测试作者） |
| 设计依据 | `docs/ARCHITECTURE.md` §2（分层）、§3（模块清单）、§4.1（crate 成员）、§5（并发）、§7（trait 与类图）、§8（策略网关）、§9（子系统）、§10（时序）、§15.6（错误码）；`docs/DATA-MODEL.md` §2（核心类型）、§3（规则）、§6（存储） |
| 边界 | 本仓库**不提供外部 C ABI、不提供网络 API、不提供插件 ABI**；对外契约只有可执行文件行为（GUI 见 `docs/UI-UX-SPEC.md`，命令行见 `docs/CLI-REFERENCE.md`） |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0 | 高见远 | 初版：按 ARCHITECTURE §4.1/§7/§9/§15.6 与 DATA-MODEL §2 汇总分层公开面、数据契约索引、trait 与服务接口、事件与状态机、错误码、稳定性政策与模块映射；方法签名一律取自已落盘章节，未新增未定义签名 |
| 2026-12-30 | v0.1.0 | 高见远 | 对齐 `ARCHITECTURE.md` 服务载体文件补齐：§8 新增 `services`（`src/services/*.rs`）与 `db`（`src/db/mod.rs`，含 `DbSink`）两行、`DbActor` 行改为 `src/state/db_actor.rs`，原「文件树缺口」段改为对齐状态说明；§4 引言补文件映射指向；文档状态口径统一为「已交付（设计期参考）」 |
| 2026-12-30 | v0.1.0 | 高见远 | **T06 解阻同步（N-01/N-02/N-05/N-07、E-11/E-12、D5/D6/D7/D2）**：§3.1 错误约定改 `Result<T, CoreError>`（删除 `PlatformError`），签名与 `ARCHITECTURE.md` §7.1 逐字一致（`&self`、`StoreScanOutcome`、`DeleteOptions`、`SafePath`/`SafeRegKey`）；删除 `ElevationProvider::run_elevated_op` 行（D6 废除 `/internal:apply-op`）；§4 增补 `DbSink` 行并标明 core 不依赖 `rusqlite`（B-10/E-12）；§2 `TraceRecord` 行按 D7 改为 `CleanupItem{selected:false}` 进清单；§5 超时三选项补 D7「默认暂停等待用户选择」；§6.1 增补「无 `PlatformError`」说明；§8 依赖方向更正为 `platform → core`、`app → core`、`app → platform`，MSRV 改 1.99 |

## 目录

- [1. 分层与 crate 公开面总览](#1-分层与-crate-公开面总览)
  - [1.1 成员与职责](#11-成员与职责)
  - [1.2 明确不提供的对外面](#12-明确不提供的对外面)
  - [1.3 与文档的关系](#13-与文档的关系)
- [2. 核心数据契约摘要](#2-核心数据契约摘要)
- [3. 核心 trait 与接口](#3-核心-trait-与接口)
  - [3.1 PlatformProvider 体系（定义在 uninstaller-core::provider）](#31-platformprovider-体系定义在-uninstaller-coreprovider)
  - [3.2 扩展点 trait（P3 条件能力）](#32-扩展点-traitp3-条件能力)
  - [3.3 实现类型与测试替代](#33-实现类型与测试替代)
- [4. 服务与编排接口](#4-服务与编排接口)
- [5. 事件与状态机](#5-事件与状态机)
  - [5.1 事件流（ARCHITECTURE.md §5.2）](#51-事件流architecturemd-52)
  - [5.2 卸载状态机（UninstallState，ARCHITECTURE.md §9.2）](#52-卸载状态机uninstallstatearchitecturemd-92)
  - [5.3 批处理与重启清理队列](#53-批处理与重启清理队列)
- [6. 错误码参考](#6-错误码参考)
  - [6.1 错误层级（thiserror，ARCHITECTURE.md §9.7）](#61-错误层级thiserrorarchitecturemd-97)
  - [6.2 稳定错误码最小集（ARCHITECTURE.md §15.6，完整表在 M2 补全）](#62-稳定错误码最小集architecturemd-156完整表在-m2-补全)
  - [6.3 i18n 键命名规则（ARCHITECTURE.md §15.6）](#63-i18n-键命名规则architecturemd-156)
- [7. API 稳定性与 SemVer 政策](#7-api-稳定性与-semver-政策)
- [8. 版本与模块 → 文件映射](#8-版本与模块--文件映射)
- [9. 相关文档](#9-相关文档)

---

## 1. 分层与 crate 公开面总览

### 1.1 成员与职责

| crate | 职责（`docs/ARCHITECTURE.md` §3、§4.1） | 公开面与可见性边界 | 依赖方向 | 稳定性承诺 |
| --- | --- | --- | --- | --- |
| `uninstaller-core` | 纯逻辑：领域类型、搜索与去重、策略判定、计划与勾选、状态机、导出、i18n、配置模型、日志抽象、trait 定义 | 公开：`types/*`、`errors`、`provider`（trait）、各服务结构体与纯函数；**不得 `use windows::*`**，不直接读写文件系统/注册表 | 仅依赖第三方纯 Rust crate（`serde`、`thiserror`、`regex`、`time`、`sha2` 等，见 §15.1） | **GA 后公共 API 遵循 SemVer**（§7） |
| `uninstaller-platform` | `PlatformProvider` 及子 trait 的 Windows 实现；`ProtectedOps` 执行端；能力探测 | 公开：`WindowsProvider`、`WindowsOps`、`WindowsTraceProvider` 等实现类型与 `PlatformCapabilities`；**唯一允许调用 Win32 的 crate** | 依赖 `uninstaller-core`（实现其 trait）+ `windows`/`windows-core`/`windows-future`/`winreg` | 平台内部契约（§7），破坏性变更随核心一并升版 |
| `uninstaller-app` | 二进制 `rust-uninstaller`：eframe UI、CLI、单实例、托盘、任务调度桥、`DbActor` | **不对外暴露库 API**（二进制 crate）；对外契约是进程行为 + CLI + 界面 | 依赖 core、platform、`eframe`/`tray-icon`/`rusqlite` 等 | 无库 API 承诺；CLI 契约见 `docs/CLI-REFERENCE.md` |
| `uninstaller-driver` | minifilter 文件监控 + 注册表回调增强，**P3 条件能力** | 仅经 `TraceEnhancer` trait 被 platform 可选接入；`exclude` 于默认构建（§4.1、§15.3） | 独立构建流水线（WDK/内核绑定），不进入默认依赖图 | 不承诺（条件触发，见 §7） |

**方向说明**：Cargo 依赖方向是 `uninstaller-platform → uninstaller-core`（platform 实现 core 定义的 trait），源码依赖方向是 `uninstaller-app → uninstaller-core` + `uninstaller-app → uninstaller-platform`；运行期调用方向则是 core 通过 trait 调用 platform 实现。`docs/ARCHITECTURE.md` §2 分层图的箭头表达运行期调用方向，§4.1 表与 §15.1 依赖表表达 Cargo 依赖方向。

### 1.2 明确不提供的对外面

| 面 | 结论 | 依据 |
| --- | --- | --- |
| 外部 C ABI / `cdylib` / `.def` 导出 | 无。发行形态是单一可执行文件，不提供供第三方链接的 DLL | `docs/PRD.md` §1.3；`docs/ARCHITECTURE.md` §4.1 |
| 网络 API（HTTP 客户端、远端配置、遥测上报） | 无。除用户显式触发的浏览器跳转外不发生网络行为 | `docs/ARCHITECTURE.md` §1.2（离线优先、零遥测）；`docs/PRD.md` NFR-08 |
| 插件 ABI / 动态加载扩展 | 无。扩展点只有编译期 trait（`PlatformProvider` 体系、`TraceEnhancer`） | §7.1、§9.4 |
| 公开 IPC 协议 | 无。单实例命名管道是进程内部实现，不构成对外接口 | `docs/CLI-REFERENCE.md` §1.4 |
| 脚本/自动化 API | 仅命令行五个公开参数（`/startup`、`/store_apps`、`/install`、`/install_log`、`/uninstall_service`） | `docs/PRD.md` FR-14；`docs/CLI-REFERENCE.md` |

### 1.3 与文档的关系

本文是**索引与约束摘要**：字段级定义在 `docs/DATA-MODEL.md`，行为与调用顺序在 `docs/ARCHITECTURE.md`。**M1 落地后 rustdoc 为权威**，本文与 rustdoc 的同步规则见 §7。下表中所有签名均摘自 §7.1/§7.2/§9 原文，**未新增未定义的签名**；形如 `Result<T, E>` 的返回在 §7.1 统一约定为 `Result<T, CoreError>`（**N-01 裁定：不再有 `PlatformError`**；错误层级见 §6.1，稳定错误码见 `ARCHITECTURE.md` §15.6）。

---

## 2. 核心数据契约摘要

> 只给索引与关键约束；字段级定义（类型、序列化名、不变量）见 `docs/DATA-MODEL.md` 对应章节。

| 类型 | 用途 | 关键约束 / 不变量 | 详见 |
| --- | --- | --- | --- |
| `InstalledApp` | 列表条目（去重后的应用） | `id` 由 `DedupKey` 确定性生成；`sources.len() >= 1` 且与 `source_keys` 等长；`group == Store` ⟺ `is_appx`；`size_bytes` 与 `size_unavailable_reason` 互斥；`uninstall_command` 永不进入导出 | `DATA-MODEL.md` §2.2 |
| `DedupKey` | 去重键与 `AppId` 输入 | 名称 + 发布者 + 锚点；**来源键不参与去重**，仅作为 `source_keys[]` 保留 | §2.3、§3.1 |
| `StartupEntry` | 启动项 | `enabled` 的语义由 `enabled_mechanism` 决定（`StartupApproved` / `ScheduledTaskFlag` / `ToolManaged` / `AlwaysEnabled`）；`managed_by_tool` 标记 Win7 托管；`limited_access` 表示无权限读写 | §2.4、§3.1（`EnableMechanism`） |
| `CleanupItem` | 残留/清理项 | `selected` 默认 = `risk == safe && !locked`；`locked` 命中白名单/黑名单则不可默认勾选；`origin == traced` 时 `trace_session_id` 必有；`duplicate_of` 保留合并溯源 | §2.5、§3.3、§3.4 |
| `TraceSession` / `TraceRecord` | 安装追踪会话与单条记录 | `resolved` / `partial_path` 表达路径还原程度；`Unresolved` 与 `partial_path` 条目**不进入默认勾选**，但按 D7 仍以 `CleanupItem{selected:false}`、`risk >= caution` 进入清理清单，可人工勾选（`DATA-MODEL.md` §4.2）；`degraded` + `degradations` 表达降级 | §2.6、§3.4、§4.2 |
| `UninstallSession` / `UninstallLogEntry` | 卸载/清理会话与日志 | `UninstallState` 合法迁移固定（见 §5.2）；日志 `seq` 会话内严格递增；`state` 与日志 `result` 分属两套枚举 | §2.7、§5.1 |
| `PendingDeleteEntry` | 重启后延迟删除队列 | `PendingState ∈ {queued, retried, done, failed, expired}`；带 `session_id` 归属；`done`/`failed` 为回执；重解析点记录的语义为「仅删链接」 | §2.8、§7 |
| `AppConfig` | 配置（`config.json`） | **不落任何绝对路径**；`language` 枚举非法回退 `zh-CN`；字段级默认值与损坏恢复见 §6.2 | §2.9、§6.2 |
| `BatchJob` | 批量任务 | 串行处理目标；`current_index` / `results` / `counts` 驱动 `batch-progress` | §2.10 |
| `ExportPayload` | 导出内容 | 按 `format` 与 `module` 组合；**不含卸载命令明文**；CSV 带 UTF-8 BOM | §2.11、§4 |

**规则型契约**（不属于数据结构但同样是对外可见的行为约定）：风险分级顺序与规则 ID 见 `DATA-MODEL.md` §3.3、§3.5；默认勾选与保护规则见 §3.4；`AppId` / `icon_cache_key` / 备份名的哈希算法见 `ARCHITECTURE.md` §15.4；i18n 键规则见 `ARCHITECTURE.md` §15.6。

---

## 3. 核心 trait 与接口

### 3.1 `PlatformProvider` 体系（定义在 `uninstaller-core::provider`）

所有方法返回 `Result<T, CoreError>`（**N-01 裁定：不单独定义 `PlatformError`**；错误码统一映射见 `ARCHITECTURE.md` §9.7 与 §15.6）；可降级的数据源/查询方法返回结果结构体（如 `StoreScanOutcome`）或 `Vec<…>`，把降级信息放在结果字段与 `ScanEvent::SourceDegraded` 上；`uninstaller-core` 只定义 trait，`uninstaller-platform` 提供 `WindowsProvider`，单测用 `FakePlatformProvider`（`docs/QA-PLAN.md` §2.1 L1）。

| trait | 职责 | 关键方法（原文摘要，`ARCHITECTURE.md` §7.1） | 实现约束 | 详见 |
| --- | --- | --- | --- | --- |
| `PlatformProvider` | 顶层入口：能力、时钟、系统路径 | `capabilities(&self) -> PlatformCapabilities`、`clock(&self) -> &dyn Clock`、`paths(&self) -> SystemPaths` | 能力判定必须以探测为准，不得用版本号字符串比较（ADR-010） | §7.1、§15.5 |
| `AppSourceProvider` | 应用数据源枚举 | `scan_registry_views(&self) -> Vec<RawAppRecord>`、`scan_msi_products(&self) -> Vec<RawAppRecord>`、`scan_store_packages(&self) -> StoreScanOutcome` | Store 不可用时不返回空列表的假成功：`StoreScanOutcome` 内含降级原因并映射到 `scan.store_unsupported` / `scan.source_degraded`（N-01）；三视图覆盖 64/32 位与 HKCU（§6.1） | §7.1、§6.1 |
| `IconProvider` | 图标提取与缓存目录 | `extract_icon(&self, spec: &IconSpec) -> Option<IconData>`、`cache_dir(&self) -> PathBuf` | 图标按可视区懒加载；内存 LRU 上限 64MB（NFR-01、R-07） | §7.1、§9.1 |
| `ProcessProvider` | 进程枚举、占用检测、终止 | `list_processes(&self) -> Vec<ProcessInfo>`、`who_locks(&self, paths: &[PathBuf]) -> Vec<LockInfo>`、`image_path(&self, pid: u32) -> Option<PathBuf>`、`terminate(&self, pid: u32) -> Result<(), CoreError>` | 占用检测优先 Restart Manager，失败回退 `CreateFileW(share=0)` 探测（§15.5） | §7.1、§6.2 |
| `CommandRunner` | 卸载器与外部动作执行 | `run_supervised(&self, cmd: &ParsedCommand, timeout: Duration, cancel: &CancelToken) -> RunOutcome`、`shell_exec(&self, target: &str, verb: ShellVerb) -> Result<(), CoreError>` | 必须经 Job Object 隔离（`CREATE_SUSPENDED` → Assign → Resume）；**不以退出码单独判定成功**；超时默认「暂停等待用户选择」（D7） | §7.1、§5.4 |
| `ProtectedOps` | 受保护写操作执行端 | `delete_files(&self, paths: &[SafePath], opts: &DeleteOptions) -> Vec<OpOutcome>`、`delete_registry_key(&self, key: &SafeRegKey) -> OpOutcome`、`delete_registry_value(&self, key: &SafeRegKey, name: &str) -> OpOutcome`、`export_reg_backup(&self, key: &SafeRegKey, dir: &Path) -> Result<PathBuf, CoreError>`、`service_stop(&self, name: &str) -> OpOutcome`、`service_delete(&self, name: &str) -> OpOutcome`、`unpin(&self, lnk: &SafePath) -> OpOutcome`、`assoc_delete(&self, prog_id: &str) -> OpOutcome`、`task_enable(&self, path: &str, enabled: bool) -> OpOutcome`、`task_delete(&self, path: &str) -> OpOutcome`、`task_create(&self, spec: &TaskSpec) -> OpOutcome`、`schedule_pending_delete(&self, entries: &[PendingDeleteEntry]) -> Vec<PendingDeleteEntry>` | 入参必须为 `SafePath` / `SafeRegKey` 新类型（**纯词法**构造，构造即完成规范化与词法白名单判定、不做 I/O，E-11）；I/O 复核（`GetFinalPathNameByHandleW`、重解析点逐级）由 platform 执行端每次写前执行（§8.3）；**不暴露拼接路径的入口**（§8） | §7.1、§7.2、§8 |
| `ServiceProvider` / `ComProvider` / `ShellProvider` / `SchedulerProvider` | 服务、COM、Shell、任务计划的枚举与查询 | `ServiceProvider`: `enum_services(&self) -> Vec<ServiceRecord>`、`query_service(&self, name: &str) -> Option<ServiceRecord>`；`ComProvider`: `enum_com(&self, filter: &ComFilter) -> Vec<ComRecord>`；`ShellProvider`: `resolve_shortcut(&self, lnk: &SafePath) -> Option<ShortcutRecord>`、`enum_associations(&self, prog_id: &str) -> Vec<AssocRecord>`；`SchedulerProvider`: `enum_tasks(&self) -> Vec<TaskRecord>`、`query_task(&self, path: &str) -> Option<TaskRecord>` | 查询不得产生系统写入；**写入一律经 `ProtectedOps`**（§7.1 约束 1） | §7.1、§6.3、§6.5 |
| `TraceProvider` | ETW 追踪会话 | `start_session(&self, scope: &TraceScope) -> Result<TraceSession, CoreError>`、`poll(&self) -> Vec<TraceRecord>`、`stop(&self)`、`degradations(&self) -> Vec<DegradeReason>` | 会话冲突不得静默降级：Win8+ 现代提供者会话换名重试 2 次后降级「无追踪」；Win7 `NT Kernel Logger` 独占会话**不重试**，直接提示「当前系统上追踪不可用（会话被占用）」并记 `E_ALREADY_EXISTS`（N-05）；降级必须可查询（`degradations()`） | §7.1、§6.7、§9.4 |
| `ElevationProvider` | 提权状态与自提权（**不含单动作提权子进程**） | `elevation_state(&self) -> ElevationState`、`relaunch_elevated(&self, args: &[String]) -> Result<(), CoreError>` | **无 `run_elevated_op`**（D6 废除 `/internal:apply-op`）：安装版拒绝 UAC 时进程不会启动，asInvoker 形态只做只读降级，`relaunch_elevated` 仅服务「以管理员身份重新启动」按钮；不实现运行期降权（D5 方案 A、ADR-006） | §7.1、§6.6 |
| `DbSink`（core 侧存储抽象，非 platform trait） | core 向存储层发请求的唯一抽象 | `enqueue(&self, req: DbRequest) -> Result<(), CoreError>`、`flush(&self) -> Result<(), CoreError>` | 定义在 `uninstaller-core::db`，实现是 app 的 `DbActor`（`DbSink <|.. DbActor`）；**core 不依赖 `rusqlite`**（B-10/E-12），`DbRequest`/`DbReply` 不携带 rusqlite 类型 | §7.1 约束 4、§7.2、§4 |
| `Clock` | 可注入时钟（便于单测） | `now_utc(&self) -> Timestamp` | core 规则单测不得读系统时钟 | §7.1、§2 约束 |

### 3.2 扩展点 trait（P3 条件能力）

| trait | 职责 | 接入方式 | 状态 |
| --- | --- | --- | --- |
| `TraceEnhancer` | minifilter / 注册表回调对追踪覆盖度的增强 | 作为 `TraceProvider` 的增强实现，仅在具备代码签名、多版本兼容验证与 BSOD 应急卸载路径时启用；不可用时不尝试加载，直接回退 ETW 并提示 | **P3 条件能力**（ADR-002；`ARCHITECTURE.md` §9.4） |

### 3.3 实现类型与测试替代

| 类型 | 位置 | 说明 |
| --- | --- | --- |
| `WindowsProvider` | `crates/uninstaller-platform` | `PlatformProvider` / `AppSourceProvider` 的 Windows 实现 |
| `WindowsOps` | `crates/uninstaller-platform`（`src/ops/*`） | `ProtectedOps` 实现，策略网关执行端 |
| `WindowsTraceProvider` | `crates/uninstaller-platform`（`src/etw/*`） | `TraceProvider` 实现 |
| `FakePlatformProvider` | `uninstaller-core` 的 `#[cfg(test)]` 测试替代 | 使 core 规则单测可在任意平台（含 Linux runner）运行（§7.2、`docs/QA-PLAN.md` §2.1） |

---

## 4. 服务与编排接口

> 服务均在 `uninstaller-core`（纯逻辑，§2 分层 L2），除 `DbActor`（`uninstaller-app`，独占 `rusqlite::Connection`，§5.1）与平台实现（§3）；core 的服务只在 core 侧抽象 `DbSink` 上发 `DbRequest`（`core/src/db/mod.rs`），**core 不依赖 `rusqlite`**（B-10/E-12）。**线程约束**来自 §5.1 与 §5.3~§5.5；**写操作一律回传 `ProtectedOps`**，服务自身不直接写文件系统。各服务的载体文件路径见 §8（`core/src/services/*.rs`、`app/src/state/db_actor.rs`）。

| 服务 | 职责 | 输入 → 输出 | 错误类型 | 线程约束 | 详见 |
| --- | --- | --- | --- | --- | --- |
| `ScanService` | 扫描编排、归一化去重、增量刷新、分批回填 | `full_scan(cancel, tx: Sender<ScanEvent>)`、`incremental_refresh(app_ids, cancel, tx)` | `ScanError`（`SourceDegraded`/`Encoding`/`AccessDenied`/`Cancelled`） | 运行在扫描池（1+3）；阶段 A 同步枚举、阶段 B 分片估算；先发 `Batch` 后发 `SizeUpdated` | §7.2、§9.1 |
| `DedupKey` / `AppIdentity` | 去重与稳定标识 | 归一化字段 → `AppId`（`sha256` 前 16 字节、置 v4 位、RFC 4122 小写） | —（纯函数） | 纯函数，无状态，可被测 | §7.2、§15.4；`DATA-MODEL.md` §2.3、§3.1 |
| `ResidueEngine` | 残留识别（追踪 + 启发式）、合并去重 | `collect(app, trace) -> Vec<CleanupItem>`、`merge_dedup(items) -> Vec<CleanupItem>` | 通过 `PolicyGateway` 返回 `PolicyError`；数据缺失走 `DegradeReason` | 无 UI 依赖；合并去重保持确定性顺序 | §7.2、§9.2 |
| `PolicyGateway` | 唯一策略校验入口：风险分级、白名单、穿越防护、执行前复核 | `classify(target) -> RiskVerdict`、`is_protected(path_or_key) -> bool`、`precheck(op) -> Result<(), PolicyError>` | `PolicyError`（`ProtectedPath`/`TraversalDetected`/`ProtectedPublisher`/`BackupFailed`） | **纯判定，无 I/O 副作用**；`precheck` 在每次写前**重新**执行（队列条目亦不豁免） | §7.2、§8.1~§8.4、§10.3 |
| `CleanupPlanner` | 复核树、默认勾选、清理计划、批量合并 | `build_review_tree(items) -> ReviewTree`、`default_selection(tree) -> Selection`、`build_plan(selection) -> CleanupPlan`、`merge_batch(targets) -> CleanupPlan` | 决策错误走 `PolicyError`；勾选冲突以规则表裁决 | 纯逻辑；阶段顺序固定不可由 UI 调整（ADR-009） | §7.2、§9.2；`DATA-MODEL.md` §5 |
| `UninstallOrchestrator` | 卸载向导状态机推进、超时决策、取消 | `step(session) -> UninstallState`、`on_timeout(choice: TimeoutChoice)`、`cancel()` | `ExecError`（`CommandMissing`/`ParseFailed`/`Timeout`/`SpawnFailed`/`NonZeroExit`） | 卸载执行线程 1 个；清理执行线程 1 个且串行；进度 ≤10Hz 节流 | §7.2、§9.2、§5.1、§5.5 |
| `JobSupervisor` | 外部进程隔离与整树终止 | `spawn(cmd) -> Result<ChildHandle>`、`terminate_tree()` | `SpawnFailed` 等 `ExecError` | 只在卸载执行线程调用；`CREATE_SUSPENDED` → Assign → `ResumeThread`；`KILL_ON_JOB_CLOSE` 防孤儿 | §7.2、§5.4 |
| `TraceService` | 追踪会话建模、追加、关联应用 | `begin(...)`、`append(session_id, records)`、`link_to_app(session_id, app_id)` | `Err(AlreadyExists \| AccessDenied)` 走降级提示且**不启动安装** | ETW 消费者线程 0~1 个；JSONL 追加 + SQLite 批量事务 | §7.2、§9.4、§10.4 |
| `StartupService` | 启动项建模、启停/增删 | `list(cancel) -> Vec<StartupEntry>`、`set_enabled(entry, enabled) -> OpOutcome`、`remove(entry) -> OpOutcome`、`add(draft) -> OpOutcome` | `OpError`（`AccessDenied` 等）；无权限项标 `limited_access` | 写操作经 `ProtectedOps`；Win7 走托管机制 | §7.2、§9.5；`DATA-MODEL.md` §2.4 |
| `ExportService` | HTML / XML / CSV 生成与转义 | `html_list(apps, locale) -> String`、`xml_cleanup(items, locale) -> String`、`csv_rows(rows) -> String` | `ExportError`（`Io`/`Encoding`/`DiskFull`） | 纯计算；导出内容不含卸载命令明文 | §7.2、§4；`DATA-MODEL.md` §4 |
| `ConfigService` | 配置读写、枚举校验、损坏恢复与迁移 | `load() -> AppConfig`、`save(cfg) -> Result<()>`、`validate_language(raw) -> Locale` | `ConfigError`（`Io`/`Parse`/`InvalidLanguage`/`SchemaTooNew`） | 配置路径由 `config/paths.rs` 解析；不写绝对路径（ADR-004） | §7.2、§9.6；`DATA-MODEL.md` §2.9、§6.2 |
| `DbActor` | 串行化全部 SQLite 读写（实现 core 的 `DbSink`） | `enqueue(req: DbRequest) -> Result<(), CoreError>`、`flush() -> Result<(), CoreError>` | `rusqlite` 错误上抛为 `CoreError`；损坏文件重命名后重建 | **独占连接的单个线程**；写入批量事务（追踪 500 条/批、日志 200 条/批）；`busy_timeout = 5000` | §7.2、§9.6、§5.1 |

> 说明：`DbRequest` 的变体集合由 `uninstaller-core` 在 M1 定义（本文不列举未定变体）；写入语义、表结构与迁移口径见 `docs/DATA-MODEL.md` §6。追踪与日志的批大小、并发与回退（WAL 不可用回退 `DELETE`）属实现约束，见 `docs/ARCHITECTURE.md` §9.6。

---

## 5. 事件与状态机

### 5.1 事件流（`ARCHITECTURE.md` §5.2）

```rust
pub enum ScanEvent {
    Batch(Vec<InstalledApp>),                                   // 首批 ≤200，后续每批 ≤500
    SizeUpdated { id: AppId, size_bytes: u64, estimated: bool },
    IconReady { cache_key: String, icon: IconData },
    SourceDegraded { source: AppSource, reason: DegradeReason },
    Progress { done: u32, total: u32, phase: ScanPhase },
    Finished { total: u32, elapsed_ms: u32 },
    Failed { error: CoreError },
}

pub enum TaskEvent {
    Progress { task: TaskId, done: u32, total: u32, eta_ms: Option<u32> },
    ItemResult { task: TaskId, item_id: CleanupId, result: OpOutcome },
    NeedsDecision(DecisionRequest),   // 超时三选项（D7：默认「暂停等待用户选择」，不自动破坏）、占用进程确认、二次确认
    Finished(TaskSummary),
    Cancelled(TaskSummary),
}
```

| 约束 | 规则 |
| --- | --- |
| 分批 | `ScanEvent::Batch` 首批 ≤200 条、后续每批 ≤500 条（NFR-01） |
| 节流 | 生产端「每 100ms 或每 1% 进度」先到者为上限（≤10Hz）；UI 侧合并同一任务最新进度，不排队 |
| 背压 | 有界 channel（如 1024）；生产端 `try_send`，满则丢弃中间进度事件（保留 `Finished`），不阻塞工作线程 |
| 重绘 | UI 每帧 `try_recv()` 全部待处理事件后，仅在有更新时调用一次 `request_repaint()`；空闲不轮询 |
| 顺序 | 卸载/清理动作顺序由计划固定（ADR-009），不因并发改变 |

### 5.2 卸载状态机（`UninstallState`，`ARCHITECTURE.md` §9.2）

```text
Idle → ProcessCheck → RunningUninstaller → Scanning → Review → Deleting → (RebootPending) → Done
                  ↘（强制卸载/无卸载器）──────────────────↗                         ↘ Failed
任意阶段 → Cancelled（保留已完成动作摘要）
```

- 合法迁移集合固定，在 `crates/uninstaller-core/src/session/state.rs` 实现（`ARCHITECTURE.md` §4.2、§9.2）；非法迁移属实现缺陷，须以单测覆盖（`docs/QA-PLAN.md` §6.4）。
- 阶段语义：`ProcessCheck` 占用检测；`RunningUninstaller` 执行卸载器（超时三选项由 `NeedsDecision` 承载，**D7：超时不自动终止卸载器，破坏性选项不默认聚焦**）；`Scanning` 残留识别；`Review` 复核树与默认勾选；`Deleting` 按固定阶段序执行；`RebootPending` 存在延迟删除项；`Done` 生成摘要；`Cancelled` 保留摘要并写日志。
- **取消语义**：协作式（`CancellationToken`：`Arc<AtomicBool>` + 阶段检查点）；取消 = 不再发起新动作，已启动动作按用户选择处理，已完成动作写入摘要（PRD AC-04-4）。

### 5.3 批处理与重启清理队列

| 主题 | 约定 | 依据 |
| --- | --- | --- |
| 批量任务 | 串行处理目标，每目标先复核再执行；`BatchJob.current_index` / `results` / `counts` 驱动 `batch-progress`；取消=当前项完成后停止并保留已完成日志 | §5.5；`DATA-MODEL.md` §2.10 |
| 延迟删除队列 | 文件级用 `MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`；目录只入自有队列（`kind=directory`, `state=queued`），由兜底任务自底向上删空目录 | §9.3 |
| 兜底执行器 | 计划任务 `\rust-uninstaller\PendingDeleteCleanup`（`TASK_TRIGGER_BOOT`、`SYSTEM`）运行 `rust-uninstaller.exe /internal:pending-cleanup`；逐条重过白名单、写回执（`state`/`attempts`/`last_error`/`completed_at`）；幂等（不存在记 `not-found` 视为成功） | §9.3、§10.3；`CLI-REFERENCE.md` §3.2 |
| 队列状态 | `PendingState`：`queued` → `retried` → `done` / `failed`（`expired` 按保留期策略回收）；保留期见 `DATA-MODEL.md` §7 | `DATA-MODEL.md` §2.8 |

---

## 6. 错误码参考

### 6.1 错误层级（`thiserror`，`ARCHITECTURE.md` §9.7）

```text
CoreError
├── ConfigError        (Io, Parse, InvalidLanguage, SchemaTooNew)
├── ScanError          (SourceDegraded, Encoding, AccessDenied, Cancelled)
├── PolicyError        (ProtectedPath, TraversalDetected, ProtectedPublisher, BackupFailed)
├── ExecError          (CommandMissing, ParseFailed, Timeout, SpawnFailed, NonZeroExit)
├── OpError            (AccessDenied, SharingViolation, NotFound, AlreadyExists, ServiceRunning, UnsupportedOs)
└── ExportError        (Io, Encoding, DiskFull)
```

**`CoreError` 是唯一错误枚举**：`uninstaller-core` 的 trait 方法、`uninstaller-platform` 的实现、app 的 `DbActor` 一律返回 `Result<T, CoreError>`（N-01：不设 `PlatformError`，平台 Win32 错误经 `OpError`/`ErrorCode` 归一）；每个错误携带 `code: ErrorCode`（稳定字符串 + 十六进制 `HRESULT`/`GetLastError` 原值）、`op`、`target`、`hint`；界面只展示 `op + target + 人话说明 + hint`，错误码在日志与详情区可查（PRD FR-13 规则 4；NFR-05「不展示裸错误码」）。

### 6.2 稳定错误码最小集（`ARCHITECTURE.md` §15.6，完整表在 M2 补全）

| 域 | code | 触发 | i18n 键 |
| --- | --- | --- | --- |
| Config | `config.parse_failed` | `config.json` JSON 语法/类型错误 | `error.config.parse_failed` |
| Config | `config.schema_too_new` | `schema_version` 高于程序支持 | `error.config.schema_too_new` |
| Config | `config.write_denied` | 便携目录/数据根不可写 | `error.config.write_denied` |
| Config | `config.language_invalid` | 语言值非法，已回退 `zh-CN` | `error.config.language_invalid` |
| Scan | `scan.source_access_denied` | 注册表/目录访问被拒 | `error.scan.source_access_denied` |
| Scan | `scan.source_degraded` | 来源降级（超时/解析失败） | `error.scan.source_degraded` |
| Scan | `scan.store_unsupported` | Win7 无 Appx 能力 | `error.scan.store_unsupported` |
| Scan | `scan.size_unavailable` | 目录不可读/不存在/超限 | `error.scan.size_unavailable` |
| Scan | `scan.icon_failed` | 图标提取失败（回退默认） | `error.scan.icon_failed` |
| Policy | `policy.protected_hit` | 命中白名单/黑名单 | `error.policy.protected_hit` |
| Policy | `policy.path_traversal` | 检测到 junction/symlink 穿越 | `error.policy.path_traversal` |
| Policy | `policy.backup_failed` | `.reg` 备份失败，已中止该分支 | `error.policy.backup_failed` |
| Policy | `policy.excluded_by_user` | 命中用户排除列表 | `error.policy.excluded_by_user` |
| 平台（供 Policy/Op 复用） | `op.access_denied` / `op.sharing_violation` / `op.not_found` / `op.already_exists` / `op.service_running` / `op.cancelled` / `op.unsupported_os` | 见 §9.7 映射表 | `error.op.*` |

**错误码 → 界面文案与建议动作**的关键映射（示例）：`E_ACCESS_DENIED(0x80070005)`、`E_SHARING_VIOLATION(0x80070020)`、`E_SERVICE_RUNNING(0x80070426)`、`E_CANCELLED(0x800704C7)`、`E_ALREADY_EXISTS(0x800700B7)`、`E_UNSUPPORTED_OS(0x80070032)`，完整映射表在 `errors.rs` 作为常量表（`ARCHITECTURE.md` §9.7）。

**错误码 ≠ 进程退出码**：退出码语义见 `docs/CLI-REFERENCE.md` §1.3（PRD/ARCH 未定义的取值由 M4 固化）。

### 6.3 i18n 键命名规则（`ARCHITECTURE.md` §15.6）

1. 结构 `<域>.<对象>.<动作或状态>`，全小写下划线分段（如 `error.policy.backup_failed`、`cleanup.reason.inside_install_path`）。
2. 域前缀固定集合：`error.` / `log.` / `cleanup.reason.` / `dialog.` / `wizard.` / `btn.` / `label.` / `menu.` / `status.` / `hint.` / `banner.` / `tray.`。
3. 带参词条用位置占位符 `{0}`、`{1}`（对应 `message_args`），**不使用**命名占位符。
4. 三语言同键；缺失回退 `zh-CN` 并记 Debug；`AppConfig.language` 非法值回退 `zh-CN` 并记 Warn（`docs/UI-UX-SPEC.md` §8.1）。
5. 键发布后只增不改；废弃键保留至少一个版本并加 `deprecated.` 前缀。
6. M1 只落 `zh-CN` 词条表（`uninstaller-app::i18n::catalog_zh_cn`），`zh-Hant`/`en` 随 M5 补齐；两者期间走回退链显示 `zh-CN`（不视为缺失）。

---

## 7. API 稳定性与 SemVer 政策

| 阶段 | 政策 | 依据 |
| --- | --- | --- |
| M1 ~ M6 前（GA 前） | **内部 API 可变**，不承诺向后兼容；跨里程碑的重命名/签名调整须同步本文与 `docs/ARCHITECTURE.md` 对应章节 | `docs/ROADMAP.md` M6 |
| GA 后 `uninstaller-core` | 公共 API 遵循 **SemVer**：新增（minor）向后兼容；破坏性变更须 major 并在 `CHANGELOG.md` 记录迁移说明 | 本文政策；`docs/PRD.md` NFR-06 |
| GA 后 `uninstaller-platform` | **平台内部契约**：不作为独立发布物对第三方承诺；破坏性变更随核心版本一起升级并同步 §7.1/§7.2 | 本文政策 |
| GA 后 `uninstaller-app` | 无库 API；对外契约是**可执行文件行为**（CLI 参数与退出码、界面语义 id、数据文件与注册表副作用），其兼容性由 PRD NFR 与 `docs/UI-UX-SPEC.md` §10 约束 | `docs/PRD.md` FR-14、NFR-05、NFR-06 |
| `uninstaller-driver` | 不承诺（P3 条件能力，独立构建流水线） | `ARCHITECTURE.md` §4.1、ADR-002 |

**与 rustdoc 的同步规则**：

1. **权威顺序**：M1 起 `cargo doc --workspace --no-deps` 生成的 rustdoc 为字段级与签名级的权威；本文为**入口索引与约束摘要**，两者冲突以 rustdoc 为准并回补本文。
2. **何时同步**：任何跨 crate 的公开项增删（trait 方法、公开结构体字段、错误枚举变体、事件枚举变体）必须在同一 PR 内更新本文对应表格与 `docs/ARCHITECTURE.md` 的 §7.1/§7.2/§15.6。
3. **不在本文重复的内容**：字段级定义（引 `docs/DATA-MODEL.md`）、Win32 调用细节（引 §6）、构建与依赖版本（引 §15.1/§15.4）。
4. **本文不承诺的范围**：`#[doc(hidden)]`、`pub(crate)` 与测试辅助项不在本文列出。
5. **文档注释要求**：`uninstaller-core` 公开项须有文档注释；`cargo doc` 告警零容忍（与 `missing_docs` lint 配套，见 §15.3）。

---

## 8. 版本与模块 → 文件映射

| 模块（`ARCHITECTURE.md` §3） | crate | 主文件（§4.2） | 关键公开项 |
| --- | --- | --- | --- |
| `types` | core | `src/types/{mod,app,group,startup,cleanup,trace,session,pending,config,batch,export}.rs` | `InstalledApp`、`DedupKey`、`CleanupItem`、`UninstallSession`、`AppConfig` 等 |
| `provider` | core | `src/provider.rs` | `PlatformProvider` 与全部子 trait |
| `services` | core | `src/services/{mod,scan,residue,orchestrator,trace,startup}.rs` | `ScanService`、`ResidueEngine`、`UninstallOrchestrator`、`TraceService`、`StartupService`（§4 表） |
| `db` | core | `src/db/mod.rs` | `DbRequest`、`DbReply`、`DbSink`（core 侧存储抽象，app 的 `DbActor` 实现；**core 不依赖 `rusqlite`**，B-10/E-12） |
| `search` | core | `src/search/{normalize,fuzzy,filter}.rs` | 归一化、去重键、子序列匹配、筛选 |
| `policy` | core | `src/policy/{risk,protected,rule}.rs` | 风险判定表、白名单、规则 ID |
| `plan` | core | `src/plan/{review_tree,selection,cleanup_plan}.rs` | 复核树、默认勾选、清理计划 |
| `session` | core | `src/session/{state,log_entry}.rs` | `UninstallState` 迁移、日志条目 |
| `export` | core | `src/export/{html,xml,csv,escape}.rs` | HTML/XML/CSV 与转义脱敏 |
| `i18n` | core | `src/i18n/{mod,catalog_zh_cn,catalog_zh_tw,catalog_en,format}.rs` | `Locale`、回退链、枚举校验 |
| `config` | core | `src/config/{mod,paths,migrate}.rs` | `AppConfig` 读写、路径解析、schema 迁移 |
| `logging` | core | `src/logging/{mod,redact}.rs` | 日志门面、脱敏 |
| `errors` | core | `src/errors.rs` | `CoreError` 层级、错误码、文案映射 |
| `registry` / `appx` / `icons` | platform | `src/registry/*`、`src/appx/*`、`src/icons/*` | `AppSourceProvider`、`IconProvider` 实现 |
| `process` / `exec` / `service` / `shell` / `scheduler` | platform | `src/process/*`、`src/exec/*`、`src/service/*`、`src/shell/*`、`src/scheduler/*` | `ProcessProvider`、`CommandRunner`、`JobSupervisor` 实现 |
| `etw` | platform | `src/etw/{mod,session,parse,resolve}.rs` | `TraceProvider` 实现 |
| 启动项聚合（§3 未单列模块） | platform | `src/startup/mod.rs` | Run / 启动文件夹 / 任务计划 / UWP 探测的聚合 |
| `ops` | platform | `src/ops/{mod,fs,registry,quarantine,pending_delete,audit}.rs` | `ProtectedOps` 实现 |
| `capabilities` | platform | `src/capabilities.rs`、`src/win/*` | `PlatformCapabilities`、提权检测 |
| `gl` | platform | `src/gl.rs` | `MIN_MAJOR`、`parse_gl_version(raw) -> Option<(u32,u32)>`、`supports_required(major, minor) -> bool` |
| `cli` / `single_instance` | app | `src/cli.rs`、`src/single_instance.rs` | 参数解析与转发（见 `docs/CLI-REFERENCE.md`） |
| `ui/*` / `state` / `tray` / `app.rs` | app | `src/app.rs`、`src/state/*`、`src/ui/**`、`src/tray.rs` | 界面与视图模型（见 `docs/UI-UX-SPEC.md`） |
| `i18n`（界面文案） | app | `src/i18n/{mod,keys,catalog_zh_cn,tests}.rs` | `t(key)`、`tf(key, args)`、`current_locale()`、`keys::*` 键常量 |
| `ui/gl_error` | app | `src/ui/gl_error.rs` | `GlFailure::{new, is_unsupported, version_text}`、`show(ui, failure, data_root, status)` |
| `DbActor` | app | `src/state/db_actor.rs`（`uninstaller-app` 持有 `rusqlite::Connection` 的数据库线程；实现 `core` 的 `DbSink`） | `enqueue(req)`、`flush()` |

**文件树对齐状态**：§2 分层下 L2 的五个服务类（`ScanService`、`ResidueEngine`、`UninstallOrchestrator`、`TraceService`、`StartupService`）与 `DbActor` 的载体文件已在 `docs/ARCHITECTURE.md` §4.2 补齐（`core/src/services/*.rs`、`core/src/db/mod.rs`、`app/src/state/db_actor.rs`；§3 同步新增 `services`、`db` 两行模块），本表与 §4.2 逐行对应、无剩余缺口。core 侧经 `DbSink` trait 发 `DbRequest`，实现与独占连接的线程在 app，故 Cargo 依赖方向为 `platform → core`、`app → core`、`app → platform`（core 不依赖 platform/app；`crossbeam-channel` 与 `rusqlite` 均只归 app，`ARCHITECTURE.md` §15.1、§15.7）；`services/*.rs` 超 200 行时按 §4.3 在同一目录内再拆分（只增文件、不改 crate 边界，§15.7）。

**版本信息**：编译期版本与 build 由 `build.rs` 注入（§15.4），`VERSION` 为唯一来源；界面展示位是页脚 `app-version-footer`（`docs/UI-UX-SPEC.md` §10），当前 `V0.1.0· build 2612301639`。依赖版本基线见 §15.1，工具链（**MSRV 1.99**，D2 裁决；`channel = "1.99"`）见 §15.2，`Cargo.toml` 的 `license = "Apache-2.0"`（D4）见 §15.3。

---

## 9. 相关文档

- 架构与实现约束：`docs/ARCHITECTURE.md`（§2 分层、§5 并发、§7 trait 与类图、§8 策略网关、§9 子系统、§10 时序、§15 实施基线）
- 数据契约：`docs/DATA-MODEL.md`（§2 核心类型、§3 规则、§4 导出格式、§6 存储 schema、§7 生命周期）
- 界面契约：`docs/UI-UX-SPEC.md`（§10 语义化 id、§11 UI↔数据映射）
- 命令行：`docs/CLI-REFERENCE.md`
- 使用与示例：`docs/USER-GUIDE.md`、`docs/EXAMPLES.md`、`docs/FAQ.md`
- 质量与门禁：`docs/QA-PLAN.md`（§2.1 分层策略、§3.2 门禁、§6 用例编号体系）
- 需求：`docs/PRD.md`（FR-01~FR-14、NFR-01~NFR-08）
