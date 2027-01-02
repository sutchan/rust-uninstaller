# 系统架构与技术选型

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/ARCHITECTURE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认，待开发实施（M0 文档基线已交付；M1 首批落码进行中，见 `docs/STATE.md`） |
| 责任人 | 高见远（架构师） |
| 需求来源 | `docs/PRD.md`（FR-01~FR-14、NFR-01~NFR-08，唯一需求来源） |
| 关联文档 | `docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/ROADMAP.md`、`docs/RISKS.md` |
| 交付边界 | 本文档仅描述设计，仓库当前不含 Rust 源码与 `Cargo.toml`；文中的 crate、模块与 API 映射为 M1 起的实施依据 |
| M1 实施入口 | **§15 M1 启动基线**（依赖表、工具链、工作区模板、构建配置、能力探测清单、错误码与 i18n 键规则、文件树核对）——工程师 M1 首日按此落地并回写 |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0 | 高见远 | 初版：架构原则、分层与 crate 布局、并发模型、Windows API 映射、安全策略网关、关键 ADR、构建打包、PRD 追踪对照 |
| 2026-12-30 | v0.1.0 | 高见远 | 依工程师实机复核（B-1~B-11 / C-2、C-7~C-13 / D-1~D-8）修订：修正 windows crate feature 与命名空间、eframe 改显式 `glow`（去默认 wgpu）、依赖版本 pin（`windows 0.101`、`rusqlite 0.44`、MSRV 1.95）、Job Object 改 `CREATE_SUSPENDED→Assign→Resume`、删除 `RegSaveKeyExW`、WAL 回退与 `busy_timeout`、跨卷隔离区、新增 §6.8 托盘集成约束与 §15 M1 启动基线 |
| 2026-12-30 | v0.1.0 | 高见远 | 依 `docs/QA-PLAN.md` 审计修正：结案两项待确认项（`egui_kittest` 非阻断纳入、覆盖率分 crate 判定，见 §6、§15.1、§15.3）；修正 A 组引用与示例（§8.1 二次确认分级改引 UI 规范 §5.2、§9.5 Win7 启动项改引 PRD FR-11/AC-11-1、§12 CI 行改引 §15.3、§13 `export` 行备注、§15.6 i18n 回退日志级别），§14 处理状态同步为无未关闭项 |
| 2026-12-30 | v0.1.0 | 高见远 | 新增「目录」（按 §1~§15 与二级章节生成锚点链接）；§4.2 的 `docs/` 清单补入 `CLI-REFERENCE.md`、`API-REFERENCE.md`、`USER-GUIDE.md`、`FAQ.md`、`EXAMPLES.md`；未改动任何章节编号与设计结论 |
| 2026-12-30 | v0.1.0 | 高见远 | 补齐服务载体文件与拆分口径（AU-04、文件树缺口）：§3 新增 `services`、`db` 两行；§4.2 增补 `core/src/services/{mod,scan,residue,orchestrator,trace,startup}.rs`、`core/src/db/mod.rs`、`app/src/state/db_actor.rs`；§4.3 改为「超过 200 行必须拆分、无例外」；§15.7 增补对应条目与规模约定（核对行改为「§3 模块清单的 28 个模块，`driver` 另计」） |
| 2026-12-30 | v0.1.0 | 高见远 | **裁决回写与解阻（D2/D4/D5/D6/D7/D8 + N-01/N-02/N-05/N-07、E-11/E-12、B-05/B-10）**：§1.2 最小权限行按 D5/D6 改写；§2 依赖方向更正为 `platform → core`、`app → core`、`app → platform`（core 不依赖 platform/app）；§6.6 提权边界改「安装版 `requireAdministrator` + 便携版零例外（废除 `/internal:apply-op`）」；§6.7 会话冲突按 Win8+ 重试 / Win7 不重试分流；§7.1/§7.2 统一 `Result<T, CoreError>` 与 `StoreScanOutcome`，新增 `DbSink` 抽象并落实 core 不依赖 `rusqlite`；§8 增补 `SafePath`/`SafeRegKey` 分层与 `WinSafePath::verify`；§8.1 风险表补 `locked` 列、默认勾选改为 `(risk == safe) && !locked && …`、删除 `critical && locked` 的等级 3 矛盾；§5.4/§9.2 超时默认「暂停等待用户选择」；§9.3/§9.4 便携零例外与 `partial_path` 进清单但默认不勾选（D7）；§10 时序图 `DbActor`→`DbSink`；ADR-001/006、§12、§13、§14 A-05、§15.1~§15.4、§15.7 全量对齐（MSRV 1.99、`license = "Apache-2.0"`、build 号只注入不回写、M1~M5 未签名 + sha256、D3 工具降级与 GATE/QG 口径对齐） |

## 目录

- [1. 架构原则与约束](#1-架构原则与约束)
  - [1.1 不可协商的边界（来自用户确认与 PRD §1.5）](#11-不可协商的边界来自用户确认与-prd-15)
  - [1.2 架构原则](#12-架构原则)
  - [1.3 与 PRD 的对应关系](#13-与-prd-的对应关系)
- [2. 分层架构](#2-分层架构)
- [3. 模块清单与职责](#3-模块清单与职责)
- [4. Crate 布局与文件清单](#4-crate-布局与文件清单)
  - [4.1 Workspace 成员](#41-workspace-成员)
  - [4.2 文件清单（相对仓库根，M1 起的实施蓝图）](#42-文件清单相对仓库根m1-起的实施蓝图)
  - [4.3 文件规模与拆分规则](#43-文件规模与拆分规则)
- [5. 并发模型](#5-并发模型)
  - [5.1 线程拓扑](#51-线程拓扑)
  - [5.2 事件与节流协议](#52-事件与节流协议)
  - [5.3 取消语义](#53-取消语义)
  - [5.4 长任务进程隔离（Job Object）](#54-长任务进程隔离job-object)
  - [5.5 并发删除限制](#55-并发删除限制)
- [6. Windows API 与 crate 映射表](#6-windows-api-与-crate-映射表)
  - [6.1 扫描数据源](#61-扫描数据源)
  - [6.2 进程、占用与执行](#62-进程占用与执行)
  - [6.3 服务、驱动、COM、关联、快捷方式](#63-服务驱动com关联快捷方式)
  - [6.4 延迟删除（重启后完成）](#64-延迟删除重启后完成)
  - [6.5 任务计划与启动项](#65-任务计划与启动项)
  - [6.6 提权与权限](#66-提权与权限)
  - [6.7 ETW 与可选内核能力](#67-etw-与可选内核能力)
  - [6.8 托盘与菜单集成约束（tray-icon / muda）](#68-托盘与菜单集成约束tray-icon--muda)
- [7. 平台抽象接口与类结构](#7-平台抽象接口与类结构)
  - [7.1 PlatformProvider trait 设计（供未来平台扩展，本版本仅 Windows 实现）](#71-platformprovider-trait-设计供未来平台扩展本版本仅-windows-实现)
  - [7.2 类图（核心服务与协作）](#72-类图核心服务与协作)
- [8. 安全策略网关](#8-安全策略网关)
  - [8.1 风险分级判定（policy/risk.rs）](#81-风险分级判定policyriskrs)
  - [8.2 保护白名单 / 黑名单（policy/protected.rs）](#82-保护白名单--黑名单policyprotectedrs)
  - [8.3 路径规范化与重解析点防护](#83-路径规范化与重解析点防护)
  - [8.4 执行前复核与备份](#84-执行前复核与备份)
- [9. 关键子系统设计](#9-关键子系统设计)
  - [9.1 扫描管线（FR-01 / NFR-01）](#91-扫描管线fr-01--nfr-01)
  - [9.2 卸载编排与状态机（FR-04 / FR-05 / FR-06 / FR-07）](#92-卸载编排与状态机fr-04--fr-05--fr-06--fr-07)
  - [9.3 延迟删除（PRD Q-01 / R-04 结论）](#93-延迟删除prd-q-01--r-04-结论)
  - [9.4 Install Tracker（FR-10，ETW 优先 / minifilter 条件化，PRD Q-02、Q-05、R-02）](#94-install-trackerfr-10etw-优先--minifilter-条件化prd-q-02q-05r-02)
  - [9.5 启动项管理（FR-11）](#95-启动项管理fr-11)
  - [9.6 配置与存储](#96-配置与存储)
  - [9.7 错误处理与可观测性](#97-错误处理与可观测性)
- [10. 关键调用时序](#10-关键调用时序)
  - [10.1 冷启动与扫描（M1 主路径）](#101-冷启动与扫描m1-主路径)
  - [10.2 卸载向导（FR-04 / FR-05 主流程）](#102-卸载向导fr-04--fr-05-主流程)
  - [10.3 重启后延迟删除复核（§9.3）](#103-重启后延迟删除复核93)
  - [10.4 安装追踪会话（FR-10，ETW）](#104-安装追踪会话fr-10etw)
- [11. 架构决策记录（ADR）](#11-架构决策记录adr)
  - [ADR-001 纯 Rust 原生 egui/eframe，而非 Tauri/WebView](#adr-001-纯-rust-原生-eguieframe而非-tauriwebview)
  - [ADR-002 Install Tracker 以 ETW 为主，minifilter 为 P3 条件能力](#adr-002-install-tracker-以-etw-为主minifilter-为-p3-条件能力)
  - [ADR-003 本地存储使用 SQLite（bundled）+ JSON/JSONL](#adr-003-本地存储使用-sqlitebundled-jsonjsonl)
  - [ADR-004 配置与数据路径全部相对化，M1 即按便携模式设计](#adr-004-配置与数据路径全部相对化m1-即按便携模式设计)
  - [ADR-005 单 UI 线程 + 工作线程池 + channel 事件流](#adr-005-单-ui-线程--工作线程池--channel-事件流)
  - [ADR-006 提权边界：安装版长期提权与便携版零例外只读降级](#adr-006-提权边界安装版长期提权与便携版零例外只读降级)
  - [ADR-007 Clean-room 与依赖合规策略](#adr-007-clean-room-与依赖合规策略)
  - [ADR-008 注册表备份采用 .reg 导出，不做键级二进制快照](#adr-008-注册表备份采用-reg-导出不做键级二进制快照)
  - [ADR-009 清理执行严格串行且顺序固定](#adr-009-清理执行严格串行且顺序固定)
  - [ADR-010 能力探测优先于版本号判断](#adr-010-能力探测优先于版本号判断)
- [12. 构建、打包与发布架构](#12-构建打包与发布架构)
- [13. 与 PRD 的需求追踪对照表（模块 → 需求）](#13-与-prd-的需求追踪对照表模块--需求)
- [14. 与 PRD 的复核发现（技术可行性审视，不改 PRD）](#14-与-prd-的复核发现技术可行性审视不改-prd)
- [15. M1 启动基线](#15-m1-启动基线)
  - [15.1 最终依赖清单（M1 落地的 Cargo.toml 依据）](#151-最终依赖清单m1-落地的-cargotoml-依据)
  - [15.2 rust-toolchain.toml](#152-rust-toolchaintoml)
  - [15.3 Cargo.toml 工作区最小模板与 CI 门禁约定](#153-cargotoml-工作区最小模板与-ci-门禁约定)
  - [15.4 两条构建配置、build.rs 契约与哈希规则](#154-两条构建配置buildrs-契约与哈希规则)
  - [15.5 Windows 最低 API 级别 / 能力探测清单（capabilities.rs 输入规格）](#155-windows-最低-api-级别--能力探测清单capabilitiesrs-输入规格)
  - [15.6 错误码最小集与 i18n 键命名规则](#156-错误码最小集与-i18n-键命名规则)
  - [15.7 文件树补齐与三方一致性核对](#157-文件树补齐与三方一致性核对)

---

## 1. 架构原则与约束

### 1.1 不可协商的边界（来自用户确认与 PRD §1.5）

1. **交付范围**：本轮只交付文档，不创建 `Cargo.toml`、源码或可执行产物。任何架构决策必须可由后续里程碑直接实施，但不越界落码。
2. **技术选型**：纯 Rust 原生 GUI（`egui` / `eframe`），全栈 Rust，**无 WebView、无前端运行时**；不引入 Node/Electron/Tauri。
3. **平台范围**：仅 Windows（Win7 SP1 / 8 / 8.1 / 10 / 11；x86 / x64；Win11 ARM64 通过 x64 模拟）。**明确不做 macOS / Linux**，但核心逻辑经平台抽象接口隔离，未来可扩展（PRD NFR-02「预留扩展」）。
4. **功能范围**：覆盖 PRD FR-01~FR-14；P3 能力（内核 minifilter 驱动、原生 ARM64、替换系统「添加/删除程序」）设计预留、不作为 v1.0 门槛。

### 1.2 架构原则

| 原则 | 落地要求 | 对应需求 |
| --- | --- | --- |
| clean-room | 全部数据模型、接口、文案、导出格式、视觉资产独立设计；不采用参考产品的私有格式、激活密钥体系、驱动二进制与美术资源 | NFR-08、R-08 |
| 离线优先、零遥测 | 除用户显式触发的浏览器跳转（Ctrl+W / Ctrl+G）外，不发生任何网络行为；无账号、无上报、无云端配置 | NFR-08、R-12 |
| 最小权限 | 安装版声明 `requireAdministrator`（拒绝 UAC 则 Windows 不创建进程）；便携版 `asInvoker` 且**零例外**——需管理员权限的动作禁用并提示改用安装版，不做单动作提权写入（**D6**，原 `/internal:apply-op` 已废除）；asInvoker 形态下只读能力完整可用（**D5 方案 A**） | FR-13、NFR-03 |
| 失败安全、默认不删除 | 任何写操作必须先通过安全策略网关；未通过分类或存在歧义的项默认不勾选、不删除；删除前复核存在性与属性 | FR-05、NFR-04、R-01 |
| 可审计 | 每次「尝试」都产生结构化日志条目（含错误码）；注册表修改前导出 `.reg` 备份；复核清单可导出 XML | FR-08、NFR-04 |
| 默认降级而非失败 | 能力探测优先于版本硬编码；能力缺失时隐藏入口或显式标注降级，不静默失败、不崩溃 | NFR-02、R-06 |
| 单线程 UI、后台一切 | UI 线程只做渲染与事件分发；扫描、大小估算、图标提取、删除、追踪全部在工作线程，主线程单次阻塞 ≤50ms | NFR-01 |
| 可测试的核心 | `uninstaller-core` 不依赖任何 Win32 调用（输入为数据、输出为决策），风险分级、去重、模糊匹配、导出生成、状态机均可在无 Windows 环境单测 | NFR-06 |

### 1.3 与 PRD 的对应关系

本文档覆盖 PRD §4 的全部 FR-01~FR-14 的「实现机制」与 §5 的 NFR-01~NFR-08 的「架构保障」；功能语义、优先级、验收标准以 `docs/PRD.md` 为唯一权威，本文不改写需求语义。数据结构细节见 `docs/DATA-MODEL.md`，界面与交互见 `docs/UI-UX-SPEC.md`。

---

## 2. 分层架构

```mermaid
flowchart TD
    subgraph L1["UI 层 uninstaller-app：egui/eframe + CLI + 托盘"]
        UI1["app-shell：主窗口 / 列表 / 详情 / 分组切换 / 状态栏"]
        UI2["对话框：卸载向导 / 强制删除 / 批量 / 偏好 / 导出 / 日志 / 追踪"]
        UI3["CLI 解析 + 单实例命名管道 + 托盘 Shell_NotifyIcon"]
    end

    subgraph L2["应用服务层 uninstaller-core：纯逻辑，无 Win32"]
        S1["ScanService 扫描编排 + 去重 + 增量刷新"]
        S2["UninstallOrchestrator 卸载向导状态机 + 超时策略"]
        S3["ResidueEngine 残留识别 + 追踪合并 + 风险分级"]
        S4["CleanupPlanner 复核树 + 清理计划 + 勾选规则"]
        S5["StartupService 启动项模型 + 启停语义"]
        S6["TraceService 追踪会话模型 + 合并 / 追加"]
        S7["ExportService HTML / XML / CSV + i18n 目录"]
        S8["ConfigService 配置模型 + 枚举校验 + 迁移"]
        S9["LogService 结构化日志 + 脱敏 + 轮转"]
    end

    subgraph L3["平台适配层 uninstaller-platform：PlatformProvider trait + Windows 实现"]
        P1["registry / msi / appx 数据源"]
        P2["process / job / restart-manager"]
        P3["icon 提取与缓存"]
        P4["service / driver / com / file-assoc / unpin"]
        P5["scheduler 任务计划"]
        P6["etw 追踪会话 + 可选 driver 增强"]
        P7["capabilities 能力探测 + token 提权检测"]
    end

    subgraph L4["受保护操作层 PlatformProvider::ProtectedOps：统一安全策略网关"]
        G1["PolicyGateway：路径规范化 / 白名单 / 风险判定 / 存在性复核"]
        G2["FileOps / RegistryOps / ServiceOps / ShellOps / SchedulerOps"]
        G3["Backup + Quarantine + Audit"]
        G4["PendingDelete 登记 + 重启后 SYSTEM 兜底 + 回执"]
    end

    L1 --> L2
    L2 --> L3
    L3 --> G1
    G1 --> G2
    G2 --> G3
    G2 --> G4
    G3 --> DB[("SQLite 缓存与队列<br/>config.json / JSONL 追踪 / 日志")]
    G4 --> DB
```

**依赖方向（单向、无环）**：Cargo 依赖为 `uninstaller-platform` → `uninstaller-core`（platform 实现 core 定义的 `PlatformProvider` 等 trait 并复用 `CoreError`）、`uninstaller-app` → `uninstaller-core`、`uninstaller-app` → `uninstaller-platform`（仅在装配期直接构造 `WindowsProvider` 并注入 core 服务）；**`uninstaller-core` 不依赖 `uninstaller-platform` / `uninstaller-app`**（运行时只经 trait 单向调用，下文 §2 分层图中的 L1→L2→L3 为调用序而非 Cargo 依赖）。`uninstaller-platform` 是唯一允许调用 Win32 的 crate，`uninstaller-core` 不得 `use windows::*`。`uninstaller-driver` 为条件性独立 crate，仅在 P3 阶段被 `uninstaller-platform` 通过 trait 可选接入。

**关键约束**：UI 层不得直接调用 Win32；应用服务层不得直接写文件系统（写操作必须回传给 `ProtectedOps`）；任何删除/写注册表动作必须经过 `PolicyGateway`（编译期以私有字段 + 构造函数保证，测试用 `#[cfg(test)]` 假实现）。

---

## 3. 模块清单与职责

| 模块 | crate | 职责 | 主要产出 | 对应 FR/NFR |
| --- | --- | --- | --- | --- |
| `types` | core | 领域类型：`InstalledApp`、`AppGroup`、`CleanupItem`、`UninstallSession`、`AppConfig` 等（见 `docs/DATA-MODEL.md`） | 纯数据结构 + 序列化 | 全部 |
| `search` | core | 名称归一化、子序列模糊匹配、筛选与排序、去重键计算 | 过滤结果与稳定排序 | FR-01、FR-02 |
| `policy` | core | 风险分级规则表、白名单/黑名单、路径规范化判定、规则 ID 与解释文案 | `RiskVerdict` + `reason_rule_id` | FR-05、NFR-04、R-01 |
| `plan` | core | 复核树分组（File System / Registry / Services / COM / Shortcuts）、默认勾选、批量合并去重 | `CleanupPlan` | FR-04~FR-07 |
| `session` | core | 卸载状态机 `UninstallState`、日志条目、结果摘要、取消语义 | `UninstallSession` | FR-04、FR-07、FR-08 |
| `export` | core | HTML 报告、XML 残留清单、CSV 导出与转义 | 字符串 / 字节流 | FR-08、NFR-04 |
| `i18n` | core | 词条目录、回退链、语言枚举校验、日期/大小/复数格式化 | `Locale` + 格式化函数 | FR-09、NFR-06 |
| `config` | core | 配置模型、JSON 读写、字段级默认值与容错、schema 版本 | `AppConfig` | FR-09、FR-12、NFR-07 |
| `logging` | core | 日志级别、结构化字段、脱敏规则、保留策略 | 日志记录与文件轮转策略 | FR-08、NFR-07、R-12 |
| `errors` | core | `thiserror` 错误层级与错误码到 UI 文案/建议动作的映射 | 错误枚举 + 映射表 | FR-13、NFR-04 |
| `provider`（trait 定义） | core | `PlatformProvider` 及子 trait 接口定义，供 core 编译期解耦 | trait 集合 | 全部 |
| `services` | core | 服务编排层：`ScanService`、`ResidueEngine`、`UninstallOrchestrator`、`TraceService`、`StartupService`（§7.2 类图，载体文件见 §4.2 `src/services/*`） | 扫描/残留/卸载/追踪/启动项的服务门面 | FR-01、FR-04~FR-07、FR-10、FR-11 |
| `db` | core | `DbRequest` / `DbReply` 类型与 `DbSink` trait（core 侧发送抽象；实现与独占连接的线程 `DbActor` 在 app，见 §5.1、§9.6、§15.1） | 数据访问请求类型与发送抽象 | NFR-01、NFR-07 |
| `registry` | platform | 卸载键、Windows Installer 产品、Appx 注册表兜底、Classes、Run 键读写 | `Vec<RawAppRecord>` | FR-01、FR-06、FR-11 |
| `appx` | platform | `PackageManager` 枚举与移除、清单读取、显示名解析 | Store 应用记录 | FR-01、FR-07 |
| `icons` | platform | `DisplayIcon` / 包徽标 / 可执行文件图标提取与磁盘缓存 | 图标缓存键 + RGBA | FR-01、R-07 |
| `process` | platform | 进程枚举与路径匹配、占用检测、Job Object 隔离与进程树终止 | 进程列表、占用映射 | FR-04、FR-05、R-03 |
| `exec` | platform | 卸载器命令行解析、`CreateProcessW`、超时与退出码、`ShellExecuteExW` 跳转与提权 | 子进程句柄与执行结果 | FR-04、FR-03、FR-13 |
| `service` | platform | 服务/驱动枚举、停启、删除、依赖查询、INF 包卸载 | 服务记录与结果 | FR-06、FR-11 |
| `shell` | platform | ShellLink 解析、unpin、文件关联解析与清理、快捷方式扫描 | 关联项清单 | FR-06、FR-05 |
| `scheduler` | platform | 任务计划枚举（登录/启动触发）、启停、删除、自建清理任务 | 启动项记录 | FR-11、FR-05 |
| `etw` | platform | ETW 实时会话、事件解析、进程树过滤、路径解析、降级判定 | `TraceRecord` 流 | FR-10 |
| `ops` | platform | 受保护操作实现、策略网关执行端、备份/隔离区、延迟删除与重启兜底 | 操作结果 + 审计条目 | FR-05、FR-06、NFR-04 |
| `capabilities` | platform | 能力探测（Store、ETW、任务计划、驱动可用性）、令牌提权状态、便携模式运行态 | `PlatformCapabilities` | FR-13、NFR-02 |
| `gl` | platform | `glGetString(GL_VERSION)` 原文解析与最低版本判定（`MIN_MAJOR = 2`），纯字符串逻辑无 Win32 调用 | `parse_gl_version` / `supports_required` | NFR-02、R-13（T15） |
| `ui/*` | app | 主壳、列表、详情、分组切换、筛选栏、状态栏、对话框、控件 | 渲染与交互 | FR-01~FR-09、FR-11、NFR-05 |
| `cli` / `single_instance` | app | 参数解析与转发、单实例、退出码 | 进程入口行为 | FR-14 |
| `tray` | app | 托盘图标与菜单（Install & Trace 入口） | 托盘菜单 | FR-10 |
| `state` | app | UI 状态容器与后台任务桥接（channel、取消令牌、进度节流）；`state/actions`（四项跳转判定与执行，`Jump` 枚举）、`state/config_io`（`config.json` 读写与 `ConfigIssue` 分级日志） | 视图模型 | NFR-01、AC-13-2 |
| `i18n`（`src/i18n/*`） | app | 界面文案查表：`t()`/`tf()` 占位符替换、`[自身, zh-CN]` 回退链与日志口径、`keys.rs` 键常量、`catalog_zh_cn.rs` 词条表 | 界面字符串 | FR-09、NFR-06（T14） |
| `ui/gl_error` | app | 渲染不可用（OpenGL < 2.0）独立错误界面：三项建议 +「保存日志」（`<data_root>/logs/gl-error.log`） | 独占窗口的错误页 | NFR-02、R-13（T15） |
| `ui/theme` | app | 主题 color token 表（明/暗两套，`docs/UI-UX-SPEC.md` §7.1）与 `apply`（写入 egui 全局样式，仅色值） | `TOKENS`、`color`、`apply` | FR-09、NFR-05（T16 的 TC-THEME-005） |
| `driver`（条件性） | driver | minifilter 文件监控 + 注册表回调增强，仅 P3 | 事件流 | FR-10、R-02 |

---

## 4. Crate 布局与文件清单

### 4.1 Workspace 成员

| 成员 | 定位 | 依赖 | 是否调用 Win32 | 交付阶段 |
| --- | --- | --- | --- | --- |
| `crates/uninstaller-core` | 纯逻辑：类型、搜索、策略、计划、状态机、导出、i18n、配置模型、日志抽象 | 第三方纯 Rust crate（`serde`、`thiserror`、`regex`、`time`） | 否（可用 `#[cfg(test)]` 假实现跑在 Linux CI 上） | M1 起 |
| `crates/uninstaller-platform` | Windows 适配：`PlatformProvider` 的 Windows 实现、受保护操作执行端 | `windows`、`winreg`、`uninstaller-core` | 是（唯一允许处） | M1 起 |
| `crates/uninstaller-app` | 二进制 `rust-uninstaller`：egui/eframe UI、CLI、单实例、托盘、任务调度桥 | `eframe`、`egui_extras`、`uninstaller-core`、`uninstaller-platform`、`tray-icon`、`rusqlite` | 仅经 platform 间接使用 | M1 起 |
| `crates/uninstaller-driver` | 条件性 minifilter 驱动与注册表回调（P3） | WDK / 内核绑定，独立构建流水线 | 是（内核态） | P3，条件触发 |

`rust-uninstaller` 单二进制为核心分发形态（PRD §1.3）；不拆 DLL、不安装运行库依赖（MSVC 静态 CRT，见 §11）。

### 4.2 文件清单（相对仓库根，M1 起的实施蓝图）

```text
Cargo.toml                              # workspace 根，[workspace] members + 统一 lint/优化配置
rust-toolchain.toml                     # 固定稳定版工具链与 components
VERSION                                 # 版本唯一来源（0.1.0）
CHANGELOG.md                            # 版本变更记录
deny.toml                               # cargo-deny：许可证与漏洞审计（NFR-08）
.cargo/config.toml                      # 目标端 rustflags：MSVC 目标 +crt-static（见 §15.3）
crates/uninstaller-core/
  Cargo.toml
  src/lib.rs                            # 模块导出与 prelude
  src/errors.rs                         # CoreError 层级 + 错误码枚举 + 文案映射
  src/version.rs                        # 编译期版本与 build（build.rs 注入）
  src/types/mod.rs
  src/types/app.rs                      # InstalledApp / AppIdentity / SizeEstimate
  src/types/group.rs                    # AppGroup / AppSource
  src/types/startup.rs                  # StartupEntry / StartupSource / StartupScope
  src/types/cleanup.rs                  # CleanupItem / CleanupKind / RiskLevel / SelectionState
  src/types/trace.rs                    # TraceSession / TraceRecord / TraceOrigin
  src/types/session.rs                  # UninstallSession / UninstallState / UninstallLogEntry
  src/types/pending.rs                  # PendingDeleteEntry / PendingState
  src/types/config.rs                   # AppConfig / 枚举（语言、主题、工具栏位置、日志级别）
  src/types/batch.rs                    # BatchJob / BatchKind / BatchOutcome
  src/types/export.rs                   # ExportPayload / ReportField 定义
  src/search/mod.rs
  src/search/normalize.rs               # 名称/发布者/路径归一化、去重键计算
  src/search/fuzzy.rs                    # 子序列匹配、得分与排序
  src/search/filter.rs                  # 分组/Traced/最近安装筛选
  src/policy/mod.rs                      # 策略入口：classify() / 白名单查询
  src/policy/risk.rs                     # 三级风险判定表与规则 ID
  src/policy/protected.rs                # 系统关键路径、注册表保护分支、受保护发布者
  src/policy/rule.rs                     # 规则集加载与用户排除列表合并
  src/plan/mod.rs
  src/plan/review_tree.rs                # 复核树分组、计数、大小汇总
  src/plan/selection.rs                  # 默认勾选（safe）+ 二次确认判定
  src/plan/cleanup_plan.rs               # 计划构建、批量合并去重、顺序（unpin → 服务 → 注册表备份 → 文件）
  src/session/mod.rs
  src/session/state.rs                   # UninstallState 状态机与合法迁移
  src/session/log_entry.rs               # 日志条目构造与 seq 分配
  src/export/mod.rs
  src/export/html.rs                     # 单文件 HTML 报告（内联 CSS，无外链）
  src/export/xml.rs                      # 残留清单 XML
  src/export/csv.rs                      # 可选 CSV（列定义见 DATA-MODEL）
  src/export/escape.rs                   # HTML/XML/CSV 转义与脱敏
  src/i18n/mod.rs                        # Locale、回退链、枚举校验
  src/i18n/catalog_zh_cn.rs              # 简中基线词条（全量）
  src/i18n/catalog_zh_tw.rs              # 繁中（台湾用语）
  src/i18n/catalog_en.rs                 # 英文
  src/i18n/format.rs                     # 日期、字节、复数、序号格式化
  src/config/mod.rs                      # AppConfig 读写、字段级默认值、损坏恢复
  src/config/paths.rs                    # 配置路径解析（安装模式 / 便携相对路径）
  src/config/migrate.rs                  # config schema 版本迁移
  src/logging/mod.rs                     # 日志门面、级别、轮转策略
  src/logging/redact.rs                  # 命令行/用户名/令牌脱敏
  src/provider.rs                        # PlatformProvider 与子 trait 定义（core 内）
  src/services/mod.rs                    # 服务门面：构造与依赖注入（provider 句柄、DbSink、取消令牌）
  src/services/scan.rs                   # ScanService：阶段 A 同步枚举 → 分批回填 → 阶段 B 分片估算 → 去重
  src/services/residue.rs                # ResidueEngine：追踪残留 + 启发式残留识别（collect）与合并去重
  src/services/orchestrator.rs           # UninstallOrchestrator：UninstallState 推进、超时决策、取消
  src/services/trace.rs                  # TraceService：追踪会话建模、JSONL 追加、link_to_app
  src/services/startup.rs                # StartupService：list / set_enabled / remove / add（写经 ProtectedOps）
  src/db/mod.rs                          # DbRequest / DbReply 类型与 DbSink trait（core 侧发送抽象；实现与连接线程 DbActor 在 app）
crates/uninstaller-platform/
  Cargo.toml
  src/lib.rs
  src/capabilities.rs                    # 能力探测与缓存
  src/win/mod.rs                         # Win32 调用薄封装、错误码转换
  src/win/handle.rs                      # 句柄 RAII
  src/win/strings.rs                     # UTF-16 / ANSI / CP_ACP 转换
  src/win/consts.rs                      # Win32 常量、CLSID/GUID、消息与错误码常量表（M4 固化 ETW 提供者 GUID 与关键字位）
  src/registry/mod.rs
  src/registry/uninstall_keys.rs         # 卸载键三视图枚举
  src/registry/installer_products.rs     # MsiEnumProductsW / MsiGetProductInfoW
  src/registry/appx_registry.rs          # AppxAllUserStore 兜底读取
  src/registry/classes.rs                # CLSID / ProgID / shellex 查询
  src/registry/startup_keys.rs           # Run / RunOnce / StartupApproved
  src/registry/pending_rename.rs         # PendingFileRenameOperations 读写
  src/appx/mod.rs                        # PackageManager 枚举、移除、清单解析
  src/appx/powershell_fallback.rs        # 兜底（仅失败时启用，-NoProfile -NonInteractive）
  src/icons/extract.rs                   # SHGetFileInfoW / ExtractIconExW / GetDIBits
  src/icons/cache.rs                     # 磁盘 PNG 缓存 + 内存 LRU
  src/process/mod.rs                     # Toolhelp32 枚举、路径匹配
  src/process/restart_manager.rs         # RmStartSession / RmGetList 占用检测
  src/process/job.rs                     # Job Object 创建/分配/终止
  src/exec/uninstaller.rs                # 命令行解析、CreateProcessW、超时、退出码
  src/exec/shell.rs                      # ShellExecuteExW 跳转、runas 提权
  src/exec/elevation.rs                  # TokenElevation 检测、高权限单动作子进程
  src/service/mod.rs                     # 枚举/查询/停止/删除/依赖/INF 卸载
  src/shell/shortcut.rs                  # IShellLinkW 解析
  src/shell/unpin.rs                     # IStartMenuPinnedList + 快捷方式兜底
  src/shell/assoc.rs                     # 文件关联与 ProgID 解析清理
  src/scheduler/mod.rs                   # ITaskService 枚举/启停/删除/自建任务
  src/etw/mod.rs                         # ETW 会话管理、能力判定
  src/etw/session.rs                     # StartTraceW / EnableTraceEx2 / ProcessTrace
  src/etw/parse.rs                       # TdhGetEventInformation / TdhGetProperty
  src/etw/resolve.rs                     # 路径与键名重构、进程树归属
  src/ops/mod.rs                         # ProtectedOps 实现与策略网关执行端
  src/ops/fs.rs                          # 文件/目录/重解析点操作
  src/ops/registry.rs                    # 键/值操作与 .reg 导出
  src/ops/quarantine.rs                  # 隔离区（可选备份）
  src/ops/pending_delete.rs              # 延迟删除登记、重启后 SYSTEM 兜底、回执
  src/ops/audit.rs                       # 操作审计条目写入
  src/startup/mod.rs                     # 启动项聚合（Run/文件夹/任务计划/UWP 探测）
crates/uninstaller-app/
  Cargo.toml
  build.rs                               # 注入 build 号、嵌入 manifest 与 rc 资源
  resources/app.manifest                 # requireAdministrator（安装模式）+ DPI/长路径声明
  resources/app.portable.manifest        # asInvoker（便携模式，见 §15.4）
  resources/app.rc                       # 图标与版本信息（构建期由 build.rs 生成，见 §15.4）
  src/main.rs                            # 入口：CLI 解析 → 单实例 → 启动 UI / 无头分支
  src/cli.rs                             # /startup /store_apps /install /install_log /uninstall_service
  src/single_instance.rs                 # 命名管道互斥与参数转发
  src/app.rs                             # eframe App 实现、视图路由、事件循环
  src/state/app_state.rs                  # 全局状态与派生视图模型
  src/state/scan_bridge.rs                # 扫描 worker ↔ UI 的 channel 与节流
  src/state/tasks.rs                      # 长任务注册表、取消令牌、进度
  src/state/db_actor.rs                   # DbActor：独占 rusqlite::Connection 的数据库线程（enqueue / flush）
  src/theme/mod.rs                        # 明/暗/跟随系统 + 色板 token
  src/ui/ids.rs                           # 语义化 kebab-case id 常量表（唯一登记处，与 docs/UI-UX-SPEC.md §10 一致，兼作无障碍标识）
  src/ui/shell.rs                         # app-shell 布局骨架
  src/ui/toolbar.rs                       # toolbar-container（上/下/侧）
  src/ui/list/app_list.rs                 # app-list（虚拟滚动、多选）
  src/ui/list/columns.rs                  # 列宽、排序头 sort-header
  src/ui/filter_bar.rs                    # filter-bar 与 search-box
  src/ui/detail_panel.rs                  # app-detail-panel（app-version / app-source-key）
  src/ui/group_switcher.rs                # group-switcher（4 分组，Win7 隐藏 Store）
  src/ui/status_bar.rs                    # 总数/总大小/版本页脚
  src/ui/banner.rs                        # permission-banner / portable-status-bar
  src/ui/widgets/risk_badge.rs            # risk-badge
  src/ui/widgets/virtual_list.rs          # 虚拟滚动通用列表
  src/ui/widgets/toast.rs                 # 反馈提示
  src/ui/dialogs/wizard.rs                # uninstall-wizard 步骤条与 wizard-progress
  src/ui/dialogs/review_tree.rs           # wizard-review-tree（分组、汇总、勾选）
  src/ui/dialogs/pending_delete.rs        # pending-delete-panel
  src/ui/dialogs/force_removal.rs         # force-removal-dialog
  src/ui/dialogs/batch.rs                 # batch-action-bar / batch-progress
  src/ui/dialogs/trace_install.rs         # trace-install-dialog
  src/ui/dialogs/preferences.rs           # preferences-dialog / language-selector / theme-selector
  src/ui/dialogs/export.rs                # export-dialog
  src/ui/dialogs/log_viewer.rs            # log-viewer
  src/ui/views/startup.rs                 # startup-list / startup-detail-panel / startup-action-bar
  src/tray.rs                             # tray-menu
crates/uninstaller-driver/               # P3 条件性，默认不参与 workspace 默认构建
  Cargo.toml
  src/lib.rs
  minifilter/                             # KMDF minifilter 与注册表回调（见 §9.4）
installer/
  installer.iss                           # Inno Setup 安装包脚本（含 RemoveService.cmd 生成）
assets/
  app.ico                                 # 应用图标（自研视觉资产，clean-room，见 ADR-007）
  icons/                                  # 界面单色矢量图标（禁止 emoji，见 UI 规范 §7.4）
docs/
  ARCHITECTURE.md  DATA-MODEL.md  UI-UX-SPEC.md  PRD.md  ROADMAP.md  RISKS.md  QA-PLAN.md
  CLI-REFERENCE.md  API-REFERENCE.md  USER-GUIDE.md  EXAMPLES.md  FAQ.md
```

#### 4.2.1 M1 落地与蓝图的差异（实际文件名以此为准）

| 实际文件 | 蓝图对应项 | 说明 |
| --- | --- | --- |
| `crates/uninstaller-platform/src/gl.rs` | 蓝图无 | T15 的 OpenGL 能力探测（`MIN_MAJOR = 2`、`parse_gl_version`、`supports_required`），对应 §15.1 OpenGL 行的 E-02 落点 |
| `crates/uninstaller-app/src/ui/theme.rs` | `src/theme/mod.rs`（蓝图列为独立 `theme` 模块） | 实际作为 `ui` 子模块落地（16 个明/暗 token + `apply` 写 `ctx.global_style()`），避免 M1 多一个顶层模块 |
| `crates/uninstaller-app/src/ui/gl_error.rs` | 蓝图无 | 渲染不可用独立错误界面（容器 id `gl-error-screen`，**不入** `ids::ALL`） |
| `crates/uninstaller-app/src/i18n/{mod,keys,catalog_zh_cn,tests}.rs` | 蓝图把 i18n 列在 `uninstaller-core` | M1 的界面文案表落在 app 层（core 的 `i18n` 只保留 `Locale`/回退链/校验），见 §15.6 规则 7 |
| `crates/uninstaller-app/src/ui/{tests_ui,tests_perf,tests_ids,tests_theme}.rs` | 蓝图未列测试文件 | 按用途拆分：查询型断言 / 性能预算 / id 审计 / 对比度守卫（§4.3 的测试文件规则） |
| `crates/uninstaller-app/src/ui/list/row_menu.rs` | 蓝图未列 | 列表行右键菜单（四项跳转 + Ctrl 快捷键共用 `state::actions::Jump`） |
| `crates/uninstaller-app/src/state/{actions,config_io}.rs` | 蓝图只列 `app_state`/`scan_bridge`/`tasks`/`db_actor` | `actions`：跳转判定与执行；`config_io`：`config.json` 读写（临时文件 + rename） |
| `crates/uninstaller-app/src/state/{db_actor,bg_scan}.rs` | 蓝图列 `db_actor`（`DbActor` 独占连接）/ 无 `bg_scan` | `db_actor` 落地为 `DbHandle::spawn` + `ru-db` 线程（`SqliteStore` 实现 `DbSink`，`cache` feature 下启用；关闭时为空句柄）；`bg_scan`：`ru-scan` 线程 + UI 轮询，首帧不再阻塞全量扫描（TC-PERF-001）；命中缓存的过期判定复用 core `scan::{CACHE_TTL_SECONDS, cache_is_usable}`（7 天，空集或超期即丢弃重扫） |
| `crates/uninstaller-platform/src/paths.rs` | 蓝图无 | 运行形态与数据根解析（`portable.flag`/`data` → `<exe_dir>\data`，否则 `%LOCALAPPDATA%\rust-uninstaller`），对应 §6.5 路径表与 FR-12 |
| `crates/uninstaller-app/build_support.rs` | 蓝图只列 `build.rs` | 资源渲染与编译（`render_rc` 含 `1 24` manifest、`windres` 回退），由 `build.rs` `include!` 展开（§15.4 契约第 7 条） |
| `crates/uninstaller-app/src/ui/widgets/virtual_list.rs` + `ui/list/{app_list,columns}.rs` | `src/ui/list/app_list.rs` / `widgets/virtual_list.rs` | 蓝图一致，无差异（列出以免误判为新增） |

### 4.3 文件规模与拆分规则

- **所有源代码文件单文件超过 200 行必须拆分**（按职责/关注点提取子模块——UI 抽子组件与常量、逻辑文件抽纯函数与校验器），拆分**保持公开 API 稳定**（只搬移实现，不改外部导出的签名与行为）；**无例外**，不设 400 行之类的上限放宽条款。文档（`.md`）不在此规则内。
- **拆分优先按数据流阶段**（采集 → 归一化 → 判定 → 执行），而非按 Win32 API 类别堆叠。
- `*_test.rs` 与被测文件同目录（`#[cfg(test)] mod tests;`），或测试用例 ≥ 逻辑代码 30% 时独立 `tests/` 目录。
- Windows 常量表与 GUID 表集中在 `src/win/consts.rs`（M4 补充），禁止散落在业务代码中。
- 任何单文件不得同时包含「Win32 调用」与「业务规则判定」（保证 core 可脱离 Windows 单测）。

---

## 5. 并发模型

### 5.1 线程拓扑

| 线程 / 池 | 数量 | 职责 | 与 UI 通信 |
| --- | --- | --- | --- |
| UI 线程（`eframe` 事件循环） | 1 | 渲染、输入、快捷键、状态机向前推进 | 只读 `Arc<Mutex<..>>`/`Arc<RwLock<..>>` 中的视图模型；只做 `try_recv()` + `request_repaint()` |
| 数据库线程（`DbActor`） | 1 | 独占 `rusqlite::Connection`，串行化全部 SQLite 读写（避免 `SQLITE_BUSY` 与 `Send/Sync` 问题） | 请求经 `mpsc`，结果可用回调或独立 channel 回传 |
| 扫描池 | 1+3 | 阶段 A 同步枚举；阶段 B 分片做大小估算（每源一个 job） | `mpsc::Sender<ScanEvent>` |
| 图标池 | 2 | 图标提取与 PNG 缓存（按可视区优先级队列） | `mpsc::Sender<IconReady>` |
| 卸载执行线程 | 1 | 运行自带卸载器、等待、超时、终止进程树 | `mpsc::Sender<TaskEvent>` |
| 清理执行线程 | 1 | 顺序执行删除计划（保持顺序语义，避免并发误删） | 进度按 ≤10Hz 节流 |
| ETW 消费者线程 | 0~1 | `ProcessTrace` 阻塞消费事件并写入 JSONL 缓冲 | 批量 flush 后通知 UI |
| 文件日志线程 | 1 | 接收结构化日志记录、脱敏、落盘、轮转 | 无回传（best-effort，写失败降级内存缓冲） |

**绝对约束**：UI 线程不得执行 `CreateFileW`/注册表枚举/`ProcessTrace` 等阻塞调用（NFR-01「主线程单次阻塞 ≤50ms」）。日志落盘同样在专用线程完成。

### 5.2 事件与节流协议

```rust
pub enum ScanEvent {          // 扫描 → UI
    Batch(Vec<InstalledApp>), // 首批 ≤200 条，后续每批 ≤500 条
    SizeUpdated { id: AppId, size_bytes: u64, estimated: bool },
    IconReady { cache_key: String, icon: IconData },
    SourceDegraded { source: AppSource, reason: DegradeReason }, // 权限/编码/版本降级
    Progress { done: u32, total: u32, phase: ScanPhase },
    Finished { total: u32, elapsed_ms: u32 },
    Failed { error: CoreError },
}

pub enum TaskEvent {          // 长任务 → UI
    Progress { task: TaskId, done: u32, total: u32, eta_ms: Option<u32> },
    ItemResult { task: TaskId, item_id: CleanupId, result: OpOutcome },
    NeedsDecision(DecisionRequest), // 超时三选项、占用进程确认、二次确认
    Finished(TaskSummary),          // 成功/失败/跳过计数 + 汇总
    Cancelled(TaskSummary),
}
```

- **进度节流**：生产端以「每 100ms 或每 1% 进度」二者先到者为一次发送上限（≤10Hz）；UI 侧合并同一任务的最新进度，不排队。
- **背压**：channel 为有界（如 1024）；生产端使用 `try_send`，满则丢弃中间进度事件（保留 `Finished`），不阻塞工作线程。
- **重绘**：UI 每帧 `try_recv()` 全部待处理事件后，仅在有更新时调用 `ctx.request_repaint()`；空闲时不轮询（避免 60fps 空转导致 CPU 占用）。

### 5.3 取消语义

- 每个长任务持有 `CancellationToken`（`Arc<AtomicBool>` + 每阶段检查点），取消采用**协作式**：扫描在每个注册表键/每个分片后检查；删除在每个条目后检查。
- 卸载向导阶段的取消语义（PRD FR-04「取消按钮」与 AC-04-4）：取消即「不再发起新动作」，已启动的卸载器按用户选择处理——继续等待或被 Job Object 终止；已完成动作写入日志摘要。
- 批量取消（FR-07）：正在执行项完成后停止后续项，保留已完成部分日志。

### 5.4 长任务进程隔离（Job Object）

卸载器为本进程外部代码，必须隔离（R-03）：

1. `CreateJobObjectW` + `SetInformationJobObject(JobObjectExtendedLimitInformation)`，设置 `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`（关闭句柄即整树终止）与 `JOB_OBJECT_LIMIT_BREAKAWAY_OK` 关闭（禁止子进程逃逸）。
2. `CreateProcessW` 以 **`CREATE_SUSPENDED`** 创建（`CREATE_NO_WINDOW` 不适用于需要 UI 的卸载器，仅静默路径使用）→ `AssignProcessToJobObject(job, child)` → 成功后才 `ResumeThread(thread)`。**先挂起、再入 Job、最后恢复**，避免子进程在分配前抢先生成逃逸子孙。
3. Assign 失败的处理：若 `AssignProcessToJobObject` 返回失败且 `GetLastError() == ERROR_ACCESS_DENIED`，判定为「目标已处于其他 Job」——**Win7 不支持嵌套 Job**，此时（以及 `ResumeThread` 仍需执行的前提下）降级为 `TerminateProcess` + `Toolhelp32` 枚举子孙 PID 逐个终止，并在日志记降级标记；**Win8+ 支持嵌套 Job**，通常可直接 Assign 成功，仅在失败时才降级。不要用 `IsProcessInJob` 的结果反推该分支（启动前查自身无意义）。
4. **超时（D7 裁决：暂停等待用户选择）**：默认 600s（`AppConfig.timeouts.uninstaller_secs`，PRD FR-04 规则 2 允许偏好配置）。等待使用 `WaitForSingleObject(process, 剩余毫秒)`，不忙等；剩余 30s 起 UI 显示倒计时并给出「继续等待 / 终止卸载器 / 转为强制删除」三选项（`NeedsDecision(Timeout)`）。**超时本身不触发任何破坏动作**：不自动 `TerminateJobObject`、不自动转入强制删除，界面停留在该决策点等待用户选择；破坏性选项（终止卸载器 / 转为强制删除）**不默认聚焦**，默认焦点为「继续等待」，关闭对话框等同继续等待。
5. **超时动作**：`TerminateJobObject(job, 1)` 终止整棵进程树（含卸载器派生的 msiexec/msiexec 子进程、临时安装器），等待 5s 确认退出，再收集退出码与残留扫描结果。
6. **正常退出**：读取 `GetExitCodeProcess`，但**不以退出码单独判定成功**（PRD/R-03：退出码非 0 但残留已减少时提示部分完成并继续扫描）。
7. **孤儿回收**：若进程已退出而 Job 句柄仍存活，drop 时由 `KILL_ON_JOB_CLOSE` 释放；程序异常终止时 OS 关闭句柄，子进程随之终止（避免孤儿进程残留）。
8. **GUI 交互等待**：对需要用户点击的卸载器（无 `QuietUninstallString`），不做自动超时的静默等待，而是启动后 `WaitForInputIdle` 记录首帧时间，等待期间保持 UI 可响应并允许用户手工继续。

### 5.5 并发删除限制

- 清理执行线程**单线程顺序执行**：删除顺序为「unpin → 服务停止/删除 → 注册表备份 → 注册表删除 → 文件/目录删除 → 延迟删除登记」（`plan/cleanup_plan.rs` 固定阶段序，见 `docs/DATA-MODEL.md` §5）。
- 批量任务串行处理目标（每目标内部先复核再执行），避免多目标并发写入同一注册表分支。
- 唯一并行的写操作：注册表 `.reg` 备份（只读导出）与文件存在性探测（只读），均在执行线程内完成，不额外开线程。

---

## 6. Windows API 与 crate 映射表

crate 基线（2026-12-30 经工程师实机复核 `cargo` 解析结果；M1 首日 pin 到 `Cargo.lock` 并提交，须通过 `cargo-deny` 许可证与漏洞审计，见 NFR-08。最终 feature 集合以 `cargo check` 的缺失提示为准，并在 M1 回写本节）：

| crate | 基线版本 | 启用的 features | 用途 | 许可证 |
| --- | --- | --- | --- | --- |
| `eframe` | 0.38（实核 0.38.1），MSRV 1.95 | `default-features = false`，`features = ["glow", "accesskit", "default_fonts", "links", "system_fonts"]` | 原生 GUI 与事件循环。**必须关闭默认 `wgpu`**（0.38 起 `glow` 不再默认）：wgpu 在 Windows 走 DX12/Vulkan，Win7 无可用后端，违反 ADR-001，详见 ADR-001 修订 | MIT/Apache-2.0 |
| `egui` | 0.38 | 默认（由 `eframe` 传递，`accesskit` 经 feature 开启） | 控件库、AccessKit 树 | MIT/Apache-2.0 |
| `egui_extras` | 0.38 | 默认 | 表格与虚拟滚动辅助 | MIT/Apache-2.0 |
| `windows` | 0.101（pin，提交 `Cargo.lock`；MSRV 1.85） | 见 §15.1 feature 全集（含 T09 增列 `Win32_System_LibraryLoader`、`Win32_UI_HiDpi`） | Win32 / WinRT 绑定（ADR-010 十二项运行时探测；探测清单见 §15.1） | MIT/Apache-2.0 |
| `windows-core` | 0.101（与 `windows` 同版本） | 默认 | 手写未公开接口 `IStartMenuPinnedList` 的 COM 接口与 `#[implement]` 宏 | MIT/Apache-2.0 |
| `windows-future` | 0.101（与 `windows` 同版本） | 默认 | `IAsyncOperation`（`RemovePackageAsync` 的等待与取值） | MIT/Apache-2.0 |
| `winreg` | 0.56 | 默认 | 注册表读写封装（内部调 advapi32） | MIT |
| `rusqlite` | 0.44 | `bundled` | **仅 app**（`DbActor` 独占连接）；platform 侧为可选依赖（feature `sqlite = ["dep:rusqlite"]`，默认关闭；本机缺 `cl.exe`/Windows SDK 头文件时关闭以免阻断 `cargo check`）；core 经 `DbSink` 抽象发请求、**不依赖 `rusqlite`**（B-10/E-12）；内置 SQLite 源码，无系统 DLL 依赖 | MIT |
| `serde` / `serde_json` | 1.x | 派生宏 | 配置、JSONL 追踪、XML/JSON 中间结构 | MIT/Apache-2.0 |
| `thiserror` | 2.x | 默认 | 错误分层 | MIT/Apache-2.0 |
| `tracing` / `tracing-subscriber` / `tracing-appender` | 0.1 / 0.3 / 0.2 | 默认 | 结构化日志、级别过滤、轮转；platform（T09）新增 `tracing = { workspace = true }` 输出降级告警，禁止 `println!`/`eprintln!` | MIT |
| `regex` | 1.x | 默认 | 启发式规则与命令脱敏模式 | MIT/Apache-2.0 |
| `time` | 0.3 | 默认 | UTC 时间戳与本地化显示格式化 | MIT/Apache-2.0 |
| `image` | 0.25 | `png`, `ico` | 图标 PNG 编解码、`.ico` 解码 | MIT/Apache-2.0 |
| `tray-icon` | 0.29 | 默认 | 托盘图标与菜单（见 §6.8 集成约束） | MIT/Apache-2.0 |
| `muda` | **0.22.3**（精确 pin，提交 `Cargo.lock`，与 `tray-icon 0.29` 传递版本一致） | 默认 | 托盘菜单模型（`tray-icon` 菜单依赖；`crates/uninstaller-app/Cargo.toml` 以 `muda = { workspace = true }` 精确引用根锁定版本，防版本漂移） | MIT/Apache-2.0 |
| `sha2` | 0.10 | 默认 | `AppId`、`icon_cache_key`、备份文件名的哈希（算法见 §15.4） | MIT/Apache-2.0 |
| `crossbeam-channel` | 0.5 | 默认 | 多生产者/消费者 channel 与 `select` | MIT/Apache-2.0 |
| `parking_lot` | 0.12 | 默认 | 轻量互斥量与读写锁 | MIT/Apache-2.0 |
| `embed-resource` | 3.x（构建依赖） | 默认 | `build.rs` 中嵌入 `.rc`（图标、版本信息）与 `app.manifest` | MIT |
| `egui_kittest` | 0.38（**dev-dependency**，需 `accesskit`） | `accesskit` | UI 状态与交互测试。**已由 `docs/QA-PLAN.md` §3.6 确认**：纳入为 `uninstaller-app` 的 dev-dependency（`features = ["accesskit"]`）；M1~M2 在 CI 中**非阻断**，M3 里程碑评审后决定是否升级为阻断；**仅测试用途，不得进入发布产物**；只做三类查询型断言（语义 id 可达性、交互后状态变化、快捷键作用域焦点判定），**不做像素级 diff 阻断** | MIT/Apache-2.0 |

**ADR-010 十二项运行时探测（T09 落码；代码就位、运行实测待补，实测值须在带 Windows SDK 环境产生，不得记为通过）**：`registry_uninstall`（卸载键可读）、`msi`（`MsiEnumProductsW`）、`store_apps`（`PackageManager` 激活）、`startup_approved`（键存在）、`etw_modern` / `nt_kernel_logger`（`StartTraceW`+`ControlTraceW(STOP)`）、`task_scheduler`（COM 连接）、`restart_manager`（会话）、`nested_job`（`KILL_ON_JOB_CLOSE`）、`per_monitor_dpi`（`GetDpiForWindow` 导出）、`elevated`（`TokenElevation`）、`read_only`（派生）——逐项置位入 `PlatformCapabilities`，**不比较版本号字符串**；完整判据与探测方法见 §15.1。不采用：`tauri`（违背无 WebView 边界）、`wmi`（COM 查询慢且需 WMI 服务，仅作降级备选，默认不启用）、`winapi`（已被 `windows` 取代）、`anyhow`（core 层要求可匹配的错误类型；仅 app 层边界可选用 `eyre` 风格包装，若引入须记入 SBOM）。

### 6.1 扫描数据源

| 能力 | Win32 / WinRT 接口 | crate 特性 | 兼容版本 | 说明 |
| --- | --- | --- | --- | --- |
| 卸载键枚举 | `RegOpenKeyExW` / `RegEnumKeyExW` / `RegQueryValueExW` / `RegQueryInfoKeyW`；`winreg::RegKey::{open_subkey_with_flags, enum_keys, get_raw_value}` | `Win32_System_Registry`；`winreg::{KEY_WOW64_64KEY, KEY_WOW64_32KEY}` | Win7+ | 三视图：`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall`、`HKLM\SOFTWARE\WOW6432Node\...\Uninstall`、`HKCU\SOFTWARE\...\Uninstall`（含 HKCU Wow6432Node） |
| Windows Installer 产品 | `MsiEnumProductsW` / `MsiGetProductInfoW` / `MsiGetProductInfoExW`（`msi.dll`） | `Win32_System_ApplicationInstallationAndServicing` | Win7+ | 取 `InstallProperties` 缺失的 `WindowsInstaller=1` 条目；补充 `HKLM\SOFTWARE\Classes\Installer\UserData\*\Products\*\InstallProperties`（SID 通配，含 `S-1-5-18` 与各用户 SID） |
| Appx/MSIX 枚举 | `windows::Management::Deployment::PackageManager::{FindPackages, FindPackagesForUser}`、`windows::ApplicationModel::Package::{Id, InstalledLocation, IsFramework, IsBundle, Status}`（`FindPackages` 返回 `IIterable<Package>`）、`PackageManager::RemovePackageAsync`（返回 `IAsyncOperation`，经 `windows-future` 等待） | `Management_Deployment`、`ApplicationModel`、`Foundation_Collections`、`Win32_System_WinRT`（`RoInitialize` / `CoIncrementMTAUsage`），加 `windows-future` 依赖 | **Win8+**（Win7 无此能力） | **调用任何 WinRT 前必须先初始化**：主线程 UI 已由 `eframe`/winit 初始化 COM 时按 STA，工作线程内调用 WinRT 需 `RoInitialize(RO_INIT_MULTITHREADED)` 或 `CoIncrementMTAUsage` 并在结束前匹配 `RoUninitialize`；显示名：读 `AppxManifest.xml` 的 `Properties/DisplayName`，`ms-resource:` 引用经 `SHLoadIndirectString` 解析，失败回退 `PackageId.Name` |
| Appx 注册表兜底 | `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications\<PackageFullName>`、`...\InboxApplications`、`...\EndOfLife` | `Win32_System_Registry` | Win8+ | 仅用于判定存在性/系统预装标记；不作为主数据源 |
| Appx 兜底命令 | `powershell.exe -NoProfile -NonInteractive -Command Get-AppxPackage -AllUsers` | 无（进程） | Win8+ | 仅在 WinRT 调用失败时启用；结果按 JSON 解析；超时 15s；失败则标记来源受限 |
| 大小估算（注册表） | `EstimatedSize`（REG_DWORD，单位 KB） | — | Win7+ | 优先值；直接换算为字节（`× 1024`） |
| 大小估算（Store） | `InstallLocation` 目录递归求和；`WindowsApps` ACL 拒绝时经 Shell 枚举或标记「不可用」 | `Win32_Storage_FileSystem`、`IShellFolder`（可选） | Win8+ | 受 ACL 限制时**不**尝试提权绕过，按 PRD FR-01 异常分支标记「不可用」 |
| 图标提取 | `SHGetFileInfoW`（`SHGFI_ICON + SHGFI_LARGEICON + SHGFI_USEFILEATTRIBUTES`）、`ExtractIconExW`、`PrivateExtractIconsW`、`GetIconInfo` + `GetObjectW` + `GetDIBits`、`DestroyIcon` | `Win32_UI_Shell`（`SHGetFileInfoW`、`ExtractIconExW`）、`Win32_UI_WindowsAndMessaging`（`PrivateExtractIconsW`、`GetIconInfo`、`DestroyIcon`）、`Win32_Graphics_Gdi`（`GetObjectW`、`GetDIBits`） | Win7+ | `DisplayIcon` 形如 `path,idx` / `path,-idx` 需按逗号切分；失败回退 `InstallLocation` 下主可执行文件；再失败用分组默认图标。**`PrivateExtractIconsW` 的 `pszIcon` 参数类型为 `&[u16; 260]`（`MAX_PATH` 上限）**：路径超 259 字符时必须先取扩展/短路径或改用 `ExtractIconExW`，超长则记 Warn 并回退默认图标 |
| 已知文件夹 | `SHGetKnownFolderPath`（`FOLDERID_ProgramFiles`、`FOLDERID_ProgramFilesX86`、`FOLDERID_ProgramData`、`FOLDERID_LocalAppData`、`FOLDERID_RoamingAppData`、`FOLDERID_StartMenu`、`FOLDERID_CommonStartMenu`、`FOLDERID_Desktop`、`FOLDERID_Startup`、`FOLDERID_CommonStartup`） | `Win32_UI_Shell` | Win7+ | 禁止硬编码路径与盘符 |

### 6.2 进程、占用与执行

| 能力 | 接口 | crate 特性 | 兼容版本 | 说明 |
| --- | --- | --- | --- | --- |
| 进程枚举 | `CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS)`、`Process32FirstW/NextW` | `Win32_System_Diagnostics_ToolHelp` | Win7+ | 取 PID、父 PID、exe 名 |
| 进程镜像路径 | `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)`、`QueryFullProcessImageNameW` | `Win32_System_Threading` | Win7+ | 权限不足时降级为仅 exe 名（并标记 `partial`） |
| 占用检测（首选） | Restart Manager：`RmStartSession`、`RmRegisterResources`、`RmGetList`、`RmEndSession` | `Win32_System_RestartManager` | **Vista+** | 精确返回锁定文件的进程名与 PID |
| 占用检测（兜底） | `CreateFileW(GENERIC_READ + DELETE, share = 0)` → `ERROR_SHARING_VIOLATION(32)` / `ERROR_LOCK_VIOLATION(33)` | `Win32_Storage_FileSystem` | Win7+ | 仅判定「被占用」，不定位进程 |
| 卸载器执行 | `CreateProcessW`（`CREATE_UNICODE_ENVIRONMENT` + `CREATE_SUSPENDED`）、`ResumeThread`、`WaitForSingleObject`、`GetExitCodeProcess` | `Win32_System_Threading` | Win7+ | 命令行解析用 `CommandLineToArgvW`（`Win32_UI_Shell`），仅作参数解析，不经 shell 解释；**以 `CREATE_SUSPENDED` 创建以便先分配 Job 再恢复执行**（见 §5.4） |
| 进程树隔离 | `CreateJobObjectW`、`SetInformationJobObject`、`AssignProcessToJobObject`、`TerminateJobObject`、`QueryInformationJobObject` | `Win32_System_JobObjects` | Win7+ | 见 §5.4；**Win7 不支持嵌套 Job**，故「目标已在其他 Job」时需走降级路径 |
| 终止进程 | `TerminateProcess`、`OpenProcess(PROCESS_TERMINATE)` | `Win32_System_Threading` | Win7+ | 仅在用户确认「终止并继续」时调用 |
| 外部跳转/提权 | `ShellExecuteExW`（`lpVerb="open"` / `"runas"`，`SEE_MASK_NOCLOSEPROCESS`） | `Win32_UI_Shell` | Win7+ | 仅 `http/https` URL 与资源管理器/regedit 跳转；参数一律引号包裹 |

**卸载器命令行选择顺序**（`exec/uninstaller.rs`）：`QuietUninstallString`（仅在「静默」路径或偏好开启时）→ 若 `WindowsInstaller=1` 且存在 `ProductCode` 则 `msiexec.exe /x {ProductCode}`（带 UI）→ `UninstallString` → 无命令则引导「强制删除」（PRD FR-04 异常分支）。`rundll32 setupapi.dll,InstallHinfSection` 形式的命令按原样执行但标记 `caution`。

### 6.3 服务、驱动、COM、关联、快捷方式

| 能力 | 接口 | crate 特性 | 兼容版本 | 说明 |
| --- | --- | --- | --- | --- |
| 服务/驱动枚举 | `OpenSCManagerW`、`EnumServicesStatusExW(hSCManager, SC_ENUM_PROCESS_INFO, ...)`（返回 `ENUM_SERVICE_STATUS_PROCESS` 数组）、`QueryServiceConfigW`、`QueryServiceConfig2W` | `Win32_System_Services` | Win7+ | 用 `SERVICE_WIN32` 与 `SERVICE_DRIVER` 两类过滤；`SC_ENUM_PROCESS_INFO` 提供 PID 与更完整状态 |
| 服务停止/删除 | `ControlService(SERVICE_CONTROL_STOP)`、`QueryServiceStatusEx`、`EnumDependentServicesW`、`DeleteService`、`ChangeServiceConfigW` | `Win32_System_Services` | Win7+ | 删除前记录原 `StartType` 与依赖；`DeleteService` 对运行中服务返回映像删除挂起，写延迟队列 |
| 驱动 INF 包 | `SetupUninstallOEMInfW`（`setupapi.dll`） | `Win32_Devices_DeviceAndDriverInstallation` | Win7+ | 仅在能从服务键/inf 引用确认 OEM INF 名时执行；失败记 Warn |
| COM 组件 | 注册表：`HKCR\CLSID\{guid}\InprocServer32`（默认值 = DLL 路径）、`LocalServer32`、`HKCR\TypeLib`、`HKCR\*\shellex\ContextMenuHandlers`；删除用 `RegDeleteTreeW` | `Win32_System_Registry` | Win7+ | 必须校验 DLL 路径属于目标应用（`caution`/`critical` 分级依据） |
| 快捷方式解析 | `CLSID_ShellLink` + `IShellLinkW::GetPath` + `IPersistFile::Load` | `Win32_UI_Shell`、`Win32_System_Com` | Win7+ | 用于按目标路径反查快捷方式归属 |
| 取消固定（unpin） | `IStartMenuPinnedList::RemoveFromList`（shell32 未公开接口，CLSID/IID `{a2a9545d-a0c2-42b4-9708-a0b2badd77c8}`）+ 兜底删除 `%APPDATA%\Microsoft\Internet Explorer\Quick Launch\User Pinned\StartMenu\*.lnk` 与 `TaskBar\*.lnk` | `Win32_System_Com` | Win7+ | **未公开 API，属 best-effort**：失败仅记 Warn 不阻断（PRD FR-06 规则 3、AC-06-3 要求「删除前执行并有日志」）；任务栏固定项在 Win10+ 无公开 API，`Taskband` 注册表改写为**不采用**（易破坏用户固定项） |
| 文件关联 | `HKCR\.ext`、`HKCR\OpenWithProgids`、`HKCR\Applications\<exe>`、`HKLM\SOFTWARE\Classes\<ProgID>`、`HKCU\...\Explorer\FileExts\.ext\UserChoice` | `Win32_System_Registry` | Win7+ | 仅删除「值指向目标 ProgID/DLL」的键；`UserChoice` 定为 `critical`（Windows 有哈希校验，删除后由系统重建默认项） |
| 空目录判定 | `PathIsDirectoryEmptyW`、`PathCanonicalizeW`、`GetFinalPathNameByHandleW`、`GetVolumePathNameW` | `Win32_UI_Shell`、`Win32_Storage_FileSystem` | Win7+ | 用于删除后清理空目录树 |

### 6.4 延迟删除（重启后完成）

| 项 | 接口 / 位置 | 说明 |
| --- | --- | --- |
| 原生登记 | `MoveFileExW(path, NULL, MOVEFILE_DELAY_UNTIL_REBOOT)` 或直接追加 `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\PendingFileRenameOperations`（`REG_MULTI_SZ`） | 需管理员；**仅文件级可靠** |
| 限制 | 该机制在 `Smss` 启动早期按顺序处理 `\??\` 前缀路径。**设计判断（无权威文档化结论，按最保守假设处理）**：对非空目录、目录符号链接/junction 的行为在不同版本与场景下不一致（可能删链接、也可能作用于目标），跨卷与 UNC 路径不可靠，失败无回执 | 因此本设计**不依赖**它做目录树删除（见 §9.3） |
| 设计结论 | **文件级登记 + 自建 SYSTEM 兜底 + 自检回执**（见 §9.3） | 对应 `docs/RISKS.md` R-04、PRD Q-01 |
| 重启兜底任务 | 任务计划：`ITaskService::RegisterTaskDefinition` 创建 `\rust-uninstaller\PendingDeleteCleanup`，触发器 `TASK_TRIGGER_BOOT`（Type=8），以 `SYSTEM` 身份运行 `rust-uninstaller.exe /internal:pending-cleanup`；失败时回退 `schtasks.exe /Create /SC ONSTART /RU SYSTEM` | 以 `ITaskService` 为主（见 §6.5） |
| 回执 | 兜底进程将每条结果写入 SQLite `pending_deletes`（`state` = `done` 或 `failed`、`last_error`、`attempts`），下次 GUI 启动读取并展示 `pending-delete-panel` | 满足 AC-05-4「重启后状态可查」 |

### 6.5 任务计划与启动项

| 能力 | 接口 | crate 特性 | 兼容版本 | 说明 |
| --- | --- | --- | --- | --- |
| 任务枚举 | `CoCreateInstance(CLSID_TaskScheduler)` → `ITaskService::Connect` → `GetFolder("\\")` → `ITaskFolder::GetTasks` → `IRegisteredTask::{Path, State, Definition, Xml}` | `Win32_System_TaskScheduler`、`Win32_System_Com` | Win7+ | 过滤触发器 `TASK_TRIGGER_LOGON(9)`、`TASK_TRIGGER_BOOT(8)`、`TASK_TRIGGER_SESSION_STATE_CHANGE(11)`；`Definition.Actions` 取 `IExecAction::Path/Arguments` |
| 任务启停 | `IRegisteredTask::put_Enabled`（`VARIANT_BOOL`）或 `IRegisteredTask::Stop` | 同上 | Win7+ | 禁用状态与任务计划程序一致；无需重启 |
| 任务删除 | `ITaskFolder::DeleteTask` | 同上 | Win7+ | 删除前二次确认（FR-11 异常分支） |
| 任务创建 | `ITaskService::NewTask(0)` → `ITaskDefinition` → `RegisterTaskDefinition` | 同上 | Win7+ | 用于 FR-11「新增启动项」与 §6.4 兜底任务 |
| 兜底 CLI | `schtasks.exe /Query /FO CSV /V`、`/Create`、`/Change /DISABLE`、`/Delete` | 进程 | Win7+ | 仅在 COM 失败时启用；输出按 CSV 解析 |
| Run 键 | `HKLM/HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run`、`RunOnce`（含 `WOW6432Node`） | `Win32_System_Registry` | Win7+ | 值名 = 启动项名，值数据 = 命令行 |
| 启动文件夹 | `FOLDERID_Startup`、`FOLDERID_CommonStartup` 下 `.lnk`（`IShellLinkW` 解析目标与参数） | `Win32_UI_Shell` | Win7+ | 命令行 = `"<target>" <args>` |
| 禁用状态 | `HKCU/HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\{Run,Run32,StartupFolder,StartupFolder32}`（`REG_BINARY`，首字节 `0x02`=启用 / `0x03`=禁用） | `Win32_System_Registry` | **Win8+** | Win10/11 任务管理器「启动」页同源；**Win7 无该机制**（任务管理器无启动页，msconfig 使用 `HKLM\SOFTWARE\Microsoft\Shared Tools\MSConfig\startupreg` 迁出法）→ 见 §9.5 降级结论 |
| UWP 启动项 | 无全局公开枚举 API；以任务计划（`Author`/路径含包族名）+ `HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\<PFN>\<TaskId>` 存在性探测 | `Win32_System_Registry` | Win10+ | 无法识别时跳过并记 Debug，界面标注「UWP 启动项可能不完整」（与 R-06 一致） |

### 6.6 提权与权限

| 能力 | 接口 / 机制 | 说明 |
| --- | --- | --- |
| 清单声明 | `resources/app.manifest`：`<requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>`（安装模式）；便携版为 `asInvoker` | 清单是静态资源，故用**两个 cargo feature**（`manifest-installed` / `manifest-portable`，默认前者）由 `build.rs` 经 `embed-resource` 二选一嵌入；产出两条独立构建流水线（见 §15.4）。注意 cargo 的 `profile` 是 dev/release 维度，与此无关 |
| 提权检测 | `GetTokenInformation(TokenElevation)`（`TOKEN_ELEVATION.TokenIsElevated`）、`CheckTokenMembership(NULL, AdministratorsSid)` | 判定「已提权 / 可提权 / 不可提权」三态，驱动 `permission-banner` |
| 自提权 | `ShellExecuteExW(lpVerb="runas", lpFile=自身路径, lpParameters=原始参数, SEE_MASK_NOCLOSEPROCESS)`，**仅用于 `asInvoker` 形态**的「以管理员身份重新启动」按钮 | 用户拒绝（`ERROR_CANCELLED(1223)`）→ 保持只读模式，横幅追加原因、不弹模态、不循环提权（FR-13 规则 3）。**标准安装版清单为 `requireAdministrator`，拒绝 UAC 时 Windows 不创建进程，该分支不可达**（用户裁决 D5 = Q-11 方案 A） |
| 便携零例外（不设提权子进程写路径） | 便携版不提供任何「提权子进程写系统」的通路：原 `/internal:apply-op` 单动作提权写入路径按 D6 **废除** | 用户裁决 D6 = 便携零例外硬约束：便携版主进程与任何子进程均不写 `HKCU`/`HKLM`、系统服务与计划任务；写 HKLM、删除系统目录/受保护目录、服务/驱动操作、Win7 托管启动项禁用等需管理员权限的动作在便携模式下**禁用并提示改用标准安装版**（PRD FR-12 规则 2、FR-13 规则 2、Q-12） |
| 降权 | **不可行结论**：提权后无法可靠降权（`CreateRestrictedToken` + `CreateProcessAsUserW` 需 `SeAssignPrimaryTokenPrivilege`，且受限令牌下的 shell 集成/SHELL 命名空间不完整，`SaferComputeTokenFromLevel` 亦不稳定） | 因此设计不依赖运行期降权：安装版以 `requireAdministrator` 启动、便携版本就是 `asInvoker`；**只读降级只发生在 asInvoker 形态**（便携版、非管理员组登录、策略禁止提权），不做运行期降权（PRD FR-13 规则 3、Q-11/Q-09） |
| 只读降级 | 以 `Capabilities.elevated == false` 时禁用写操作入口（按钮 disabled + tooltip 说明原因 + `permission-banner` 提示） | PRD FR-13 规则 3、NFR-03；只读清单与写操作拦截清单见 `docs/PRD.md` AC-13-2 |

### 6.7 ETW 与可选内核能力

| 能力 | 接口 | 说明 |
| --- | --- | --- |
| 实时会话 | `StartTraceW`、`EnableTraceEx2`、`OpenTraceW`、`ProcessTrace`、`ControlTraceW(EVENT_TRACE_CONTROL_STOP)`、`CloseTrace` | `Win32_System_Diagnostics_Etw`；`EVENT_TRACE_PROPERTIES` 需在 `EVENT_TRACE_PROPERTIES.LogFileMode` 置上 `EVENT_TRACE_REAL_TIME_MODE` 位 |
| 事件解析 | `TdhGetEventInformation`、`TdhGetProperty`、`TdhGetPropertySize`（`tdh.dll`） | 特性同上一行 `Win32_System_Diagnostics_Etw`（**`Tdh*` 与 `StartTraceW` 等均在同一 feature 内，无 `Win32_System_Diagnostics_Tdh`**）；事件 schema 在运行期查询，避免硬编码字段偏移 |
| 文件事件 | 提供者 `Microsoft-Windows-Kernel-File`：`Create`/`Close`/`Rename`/`SetInformation` 事件；启用文件名关键字后事件携带文件名字段 | 提供者 GUID 与关键字位在 M4 通过 `wevtutil gp Microsoft-Windows-Kernel-File /ge:true` 与 `logman query providers` 现场核对后固化到 `src/win/consts.rs`（**本文不预设 GUID，避免错误常量**） |
| 注册表事件 | 提供者 `Microsoft-Windows-Kernel-Registry`：键创建/写入/删除/重命名事件，事件含对象指针与相对键名 | 完整路径需「会话开始前建立根键指针→路径映射」+ 运行时映射表；映射缺失时记 `partial_path` 并标注（见 §9.4） |
| 进程归属 | `EVENT_RECORD::EventHeader.{ProcessId, ThreadId}` + `GetProcessTimes` 起始时间校验 + `Toolhelp32` 父链 | 进程树过滤：仅记录起点 PID 及其后代（含 PID 复用校验：PID + 创建时间二元组） |
| 会话冲突处理 | `StartTraceW` 返回 `ERROR_ALREADY_EXISTS` 或 `ERROR_ACCESS_DENIED` | **按会话类型分流（N-05 裁定）**：Win8+ 现代提供者会话 → 换用随机会话名重试 2 次，仍失败则降级为「无追踪」并在 `trace-install-dialog` 明示原因（AC-10-3）；Win7 `NT Kernel Logger` 独占会话 → **不重试**，直接明示「当前系统上追踪不可用（会话被占用）」并记 `E_ALREADY_EXISTS` |
| 权限 | 启动内核事件会话需管理员；标准安装模式满足；便携模式不提供追踪（PRD FR-12 规则 2） | 与 §6.6 权限模型一致 |
| 可选 minifilter | `FilterManager`/minifilter（`FltRegisterFilter`、`FltStartFiltering`）、`CmRegisterCallbackEx` | P3 条件能力；仅在 `crates/uninstaller-driver` 内实现，通过 `TraceEnhancer` trait 接入（见 §9.4、ADR-002） |

### 6.8 托盘与菜单集成约束（`tray-icon` / `muda`）

| 约束 | 要求 |
| --- | --- |
| 创建线程 | `TrayIconBuilder::new()` 等托盘对象**必须在 winit 事件循环所在线程创建**（`muda`/`tray-icon` 在 Windows 上绑定窗口消息循环，工作线程创建会导致菜单不响应或进程崩溃）。实现方式：在 `eframe::App::update` 首次调用时（或 `eframe` 的 creation context 回调内）创建并保存在 `App` 结构体中，随进程存活 |
| 事件转发 | 托盘与菜单事件经 `TrayIconEvent::set_event_handler` / `MenuEvent::set_event_handler` 回调，向 UI 线程 channel **发送** `AppEvent::Tray(TrayAction)`；回调内**不做任何业务逻辑**，只投递（事件线程不得直接改 UI 状态） |
| 生命周期 | 托盘图标句柄不可在创建线程之外 drop；关闭主窗口最小化到托盘时保留托盘对象，进程退出前显式移除图标（避免僵尸图标） |
| 线程与互斥 | 托盘菜单项状态（如「Install & Trace」在便携模式下禁用）由 UI 线程在 `update` 内同步刷新，不跨线程改菜单 |
| Win7 兼容性 | `tray-icon 0.29` 在 Win7 的 Shell 通知区域行为需**在 M4 前用最小样例（一个图标 + 一个菜单项 + 一次点击回传）在 Win7 SP1 x86/x64 实机验证**；若不可用则降级为「无托盘，仅主窗口」并在版本说明标注（对应 `docs/RISKS.md` R-13） |
| 冒烟用例 | 托盘创建不阻塞首帧；最小化/还原/退出后无残留图标；菜单事件到达 UI 线程后 1 帧内响应 |

---

## 7. 平台抽象接口与类结构

### 7.1 `PlatformProvider` trait 设计（供未来平台扩展，本版本仅 Windows 实现）

trait 定义在 `uninstaller-core::provider`，由 `uninstaller-platform` 实现（`WindowsProvider`）。**错误约定（N-01 裁定）**：不再单独定义 `PlatformError`，所有 trait 方法统一返回 `Result<T, CoreError>`；可降级的数据源/查询方法改返回结果结构体（如 `StoreScanOutcome`）或 `Vec<…>`，并把降级信息放在结果字段与 `ScanEvent::SourceDegraded` 上。错误码统一映射见 §9.7 与 §15.6。

签名约定：本表与 `docs/API-REFERENCE.md` §3.1 **逐字一致**（同一份签名在两处同步维护）；`&self` 为 trait 方法接收者；类型名后不加生命周期标注的均为 core 自有类型或标准库类型（`PathBuf`、`Duration`、`String`）。

| trait | 关键方法 | 承载 FR |
| --- | --- | --- |
| `PlatformProvider` | `capabilities(&self) -> PlatformCapabilities`、`clock(&self) -> &dyn Clock`、`paths(&self) -> SystemPaths` | FR-13、NFR-02 |
| `AppSourceProvider` | `scan_registry_views(&self) -> Vec<RawAppRecord>`、`scan_msi_products(&self) -> Vec<RawAppRecord>`、`scan_store_packages(&self) -> StoreScanOutcome` | FR-01 |
| `IconProvider` | `extract_icon(&self, spec: &IconSpec) -> Option<IconData>`、`cache_dir(&self) -> PathBuf` | FR-01、R-07 |
| `ProcessProvider` | `list_processes(&self) -> Vec<ProcessInfo>`、`who_locks(&self, paths: &[PathBuf]) -> Vec<LockInfo>`、`image_path(&self, pid: u32) -> Option<PathBuf>`、`terminate(&self, pid: u32) -> Result<(), CoreError>` | FR-04、FR-05 |
| `CommandRunner` | `run_supervised(&self, cmd: &ParsedCommand, timeout: Duration, cancel: &CancelToken) -> RunOutcome`、`shell_exec(&self, target: &str, verb: ShellVerb) -> Result<(), CoreError>` | FR-04、FR-03 |
| `ProtectedOps` | `delete_files(&self, paths: &[SafePath], opts: &DeleteOptions) -> Vec<OpOutcome>`、`delete_registry_key(&self, key: &SafeRegKey) -> OpOutcome`、`delete_registry_value(&self, key: &SafeRegKey, name: &str) -> OpOutcome`、`export_reg_backup(&self, key: &SafeRegKey, dir: &Path) -> Result<PathBuf, CoreError>`、`service_stop(&self, name: &str) -> OpOutcome`、`service_delete(&self, name: &str) -> OpOutcome`、`unpin(&self, lnk: &SafePath) -> OpOutcome`、`assoc_delete(&self, prog_id: &str) -> OpOutcome`、`task_enable(&self, path: &str, enabled: bool) -> OpOutcome`、`task_delete(&self, path: &str) -> OpOutcome`、`task_create(&self, spec: &TaskSpec) -> OpOutcome`、`schedule_pending_delete(&self, entries: &[PendingDeleteEntry]) -> Vec<PendingDeleteEntry>` | FR-05、FR-06、FR-11 |
| `ServiceProvider` | `enum_services(&self) -> Vec<ServiceRecord>`、`query_service(&self, name: &str) -> Option<ServiceRecord>` | FR-05、FR-06 |
| `ComProvider` | `enum_com(&self, filter: &ComFilter) -> Vec<ComRecord>` | FR-05、FR-06 |
| `ShellProvider` | `resolve_shortcut(&self, lnk: &SafePath) -> Option<ShortcutRecord>`、`enum_associations(&self, prog_id: &str) -> Vec<AssocRecord>` | FR-05、FR-06 |
| `SchedulerProvider` | `enum_tasks(&self) -> Vec<TaskRecord>`、`query_task(&self, path: &str) -> Option<TaskRecord>` | FR-11、FR-05 |
| `TraceProvider` | `start_session(&self, scope: &TraceScope) -> Result<TraceSession, CoreError>`、`poll(&self) -> Vec<TraceRecord>`、`stop(&self)`、`degradations(&self) -> Vec<DegradeReason>` | FR-10 |
| `ElevationProvider` | `elevation_state(&self) -> ElevationState`、`relaunch_elevated(&self, args: &[String]) -> Result<(), CoreError>` | FR-13 |
| `Clock`（可注入，便于单测） | `now_utc(&self) -> Timestamp` | 全部 |

约束：

1. **写操作只在 `ProtectedOps`**：`ServiceProvider`/`ComProvider`/`ShellProvider`/`SchedulerProvider` 只做枚举与查询，不产生系统写入；所有写一律经 `ProtectedOps`（§8 唯一写路径）。
2. **`ElevationProvider` 不再有 `run_elevated_op`**：原「便携模式单动作提权子进程」路径按 D6 废除（§6.6），`relaunch_elevated` 仅服务「以管理员身份重新启动」按钮。
3. **`SafePath` / `SafeRegKey` 为纯词法新类型**：构造即完成规范化与词法白名单判定、**不做 I/O**（E-11 裁定）；I/O 复核（`GetFinalPathNameByHandleW`、重解析点逐级校验）由 platform 执行端在每次写前完成（§8.3）。因此 `PolicyGateway` 保持纯判定，`ProtectedOps` 入参仍是这两个新类型，不暴露拼接路径的入口。
4. **core 侧存储抽象是 `DbSink`**（定义在 `uninstaller-core::db`，实现是 app 的 `DbActor`）：`enqueue(&self, req: DbRequest) -> Result<(), CoreError>`、`flush(&self) -> Result<(), CoreError>`。core 不依赖 `rusqlite`（B-10/E-12 裁定）：请求类型 `DbRequest` / `DbReply` 只用 core 自有类型与一次性回传通道，不携带 `rusqlite` 类型。

**provider 侧记录类型（M1 定型，字段级定义见 `docs/DATA-MODEL.md` §2 与 §6.1 列定义、`docs/IMPLEMENTATION-SPEC.md` §8.2）**：`RawAppRecord`、`StoreScanOutcome`、`IconSpec`、`IconData`、`ProcessInfo`、`LockInfo`、`ParsedCommand`、`RunOutcome`、`OpOutcome`、`SafePath`、`SafeRegKey`、`DeleteOptions`、`TaskSpec`、`ServiceRecord`、`ComRecord`、`ComFilter`、`ShortcutRecord`、`AssocRecord`、`TaskRecord`、`TraceScope`、`DegradeReason`、`SystemPaths`、`PlatformCapabilities`、`ElevationState`、`ShellVerb`、`CancelToken`、`Timestamp`、`CoreError`。

**为什么放 trait 而不是 `#[cfg(windows)]`**：NFR-02 要求「核心扫描、清理与追踪能力通过平台抽象接口隔离，便于未来扩展其他平台」；同时使 `uninstaller-core` 的规则单测可在任意平台 CI 运行（`FakePlatformProvider` 实现同一 trait）。

### 7.2 类图（核心服务与协作）

```mermaid
classDiagram
    class PlatformProvider {
        <<interface>>
        +capabilities() PlatformCapabilities
        +paths() SystemPaths
    }
    class AppSourceProvider {
        <<interface>>
        +scan_registry_views() Vec~RawAppRecord~
        +scan_msi_products() Vec~RawAppRecord~
        +scan_store_packages() StoreScanOutcome
    }
    class ProtectedOps {
        <<interface>>
        +delete_files(paths, opts) Vec~OpOutcome~
        +delete_registry_key(key) OpOutcome
        +export_reg_backup(key, dir) Result~PathBuf~
        +service_stop(name) OpOutcome
        +service_delete(name) OpOutcome
        +unpin(lnk_path) OpOutcome
        +schedule_pending_delete(entries) Vec~PendingDeleteEntry~
    }
    class TraceProvider {
        <<interface>>
        +start_session(scope) Result~TraceSession~
        +poll() Vec~TraceRecord~
        +stop()
        +degradations() Vec~DegradeReason~
    }
    class ScanService {
        -provider: PlatformProvider
        -dedup: DedupKey
        -db: DbSink
        +full_scan(cancel, tx: Sender~ScanEvent~)
        +incremental_refresh(app_ids, cancel, tx)
    }
    class ResidueEngine {
        -rules: HeuristicRules
        -policy: PolicyGateway
        +collect(app, trace) Vec~CleanupItem~
        +merge_dedup(items) Vec~CleanupItem~
    }
    class PolicyGateway {
        -protected: ProtectedRules
        +classify(target) RiskVerdict
        +is_protected(path_or_key) bool
        +precheck(op) Result~(), PolicyError~
    }
    class CleanupPlanner {
        -policy: PolicyGateway
        +build_review_tree(items) ReviewTree
        +default_selection(tree) Selection
        +build_plan(selection) CleanupPlan
        +merge_batch(targets) CleanupPlan
    }
    class UninstallOrchestrator {
        -runner: CommandRunner
        -residue: ResidueEngine
        -planner: CleanupPlanner
        -ops: ProtectedOps
        +step(session) UninstallState
        +on_timeout(choice: TimeoutChoice)
        +cancel()
    }
    class StartupService {
        -provider: PlatformProvider
        +list(cancel) Vec~StartupEntry~
        +set_enabled(entry, enabled) OpOutcome
        +remove(entry) OpOutcome
        +add(draft) OpOutcome
    }
    class TraceService {
        -provider: TraceProvider
        +begin(app_hint) TraceSession
        +append(session_id, records)
        +link_to_app(session_id, app_id)
    }
    class ExportService {
        +html_list(apps, locale) String
        +xml_cleanup(items, locale) String
        +csv_rows(rows) String
    }
    class ConfigService {
        -path: ConfigPath
        -db: DbSink
        +load() AppConfig
        +save(cfg) Result~()~
        +validate_language(raw) Locale
    }
    class DbSink {
        <<interface>>
        +enqueue(req: DbRequest) Result~(), CoreError~
        +flush() Result~(), CoreError~
    }
    class DbActor {
        -conn: Connection
        +enqueue(req: DbRequest)
        +flush()
    }
    class JobSupervisor {
        -job: Handle
        +spawn(cmd) Result~ChildHandle~
        +terminate_tree()
    }

    PlatformProvider <|.. WindowsProvider
    PlatformProvider <|.. FakePlatformProvider
    AppSourceProvider <|.. WindowsProvider
    ProtectedOps <|.. WindowsOps
    TraceProvider <|.. WindowsTraceProvider
    DbSink <|.. DbActor
    ScanService --> AppSourceProvider
    ScanService --> PolicyGateway
    ResidueEngine --> PolicyGateway
    ResidueEngine --> TraceService
    CleanupPlanner --> PolicyGateway
    UninstallOrchestrator --> CleanupPlanner
    UninstallOrchestrator --> ResidueEngine
    UninstallOrchestrator --> ProtectedOps
    UninstallOrchestrator --> JobSupervisor
    ExportService --> ConfigService
    StartupService --> ProtectedOps
    ConfigService --> DbSink
    ScanService --> DbSink
```

> **依赖方向约束（N-02 裁定）**：`core` 的两个服务只依赖 core 侧抽象 `DbSink`（定义在 `uninstaller-core::db`），**不指向 app 的 `DbActor`**；`DbActor ..|> DbSink` 是唯一实现关系。类图中的 `ScanService`/`ConfigService` 因此不构成 `core → app` 的 Cargo 依赖。

数据模型类型（`InstalledApp`、`CleanupItem`、`UninstallSession`、`AppConfig`、`StartupEntry`、`TraceRecord` 等）的字段级定义见 `docs/DATA-MODEL.md`，本图仅表达服务协作关系。

---

## 8. 安全策略网关

**唯一写路径**：`UI/编排 → CleanupPlanner（决策）→ PolicyGateway.precheck（校验）→ ProtectedOps（执行）→ Audit（记录）`。

**`SafePath` / `SafeRegKey` 边界（E-11 / B-05 / N-07 裁定，职责分层）**

| 层 | 类型 | 职责 | 是否 I/O |
| --- | --- | --- | --- |
| core（`uninstaller-core::policy::safe`） | `SafePath` / `SafeRegKey` | 纯**词法**规范化（`GetFullPathNameW` 等价规则：折叠 `.`/`..`、去掉尾部分隔符、保留盘符与 UNC 前缀、大小写折叠用于比较）+ 词法层拒绝（空串、保留设备名、ADS 流名、非法字符）+ 规范化结果的保护前缀判定 | **否**（可在任意平台单测） |
| core（`PolicyGateway`） | `classify` / `is_protected` / `precheck` | 纯判定，无 I/O 副作用；每次写前重新执行 | 否 |
| platform（`uninstaller-platform::ops`） | `WinSafePath::verify(&SafePath) -> Result<VerifiedPath, CoreError>` | `GetFinalPathNameByHandleW` 解析最终路径 + 重解析点逐级校验 + 同卷校验（§8.3 第 1、4 步） | 是 |

因此：`ProtectedOps` 的入参必须是 `SafePath` / `SafeRegKey`（**不暴露拼接路径的入口**），而「构造即校验」只承诺词法层；真正的 I/O 复核在执行端每次写前完成（`VerifiedPath` 不可由 core 伪造）。`CleanupItem.path_or_key` 仍是 `String`（可序列化与导出），由 `CleanupPlanner::build_plan` 在执行计划条目里转成 `SafePath`/`SafeRegKey`，转换失败即拒绝该条并记 `policy.protected_hit` 或 `policy.path_traversal`。

### 8.1 风险分级判定（`policy/risk.rs`）

**唯一权威表在 `docs/DATA-MODEL.md` §3.3**（含 `risk`/`locked` 两列与分组兜底映射）；本节只保留同序摘要与实现落点，两处必须逐行一致，冲突时以 `docs/DATA-MODEL.md` §3.3 为准。

判定输入：`source`（traced / heuristic）、`target_kind`、`path` 规范化结果、`publisher`、`in_target_install_path`、`shared_location`、`protected_hit`、`resolved`。判定顺序（首个命中即终止）：

| 顺序 | 条件 | 结果 | 规则 ID |
| --- | --- | --- | --- |
| 1 | 命中受保护路径/注册表分支/受保护进程（§8.2）或用户排除列表 | `critical` + `locked=true` | `risk.protected-hit` |
| 2 | 目标为服务/驱动/系统路径计划任务、系统级 COM（InprocServer32 指向 System32/SysWOW64）、`UserChoice` 键 | `critical` + `locked=false` | `risk.system-tier` |
| 3 | 目标位于共享目录（`Program Files\Common Files`、`ProgramData` 根、`Windows\Temp` 共享子树）或名称模糊匹配（非精确、子序列命中） | `caution` + `locked=false` | `risk.shared-or-fuzzy` |
| 4 | 存在追踪记录且操作类型命中该应用（`source=traced` 且 `resolved=true`） | `safe` + `locked=false` | `risk.traced-exact` |
| 5 | 路径位于目标 `install_location` 子树内且名称/发布者精确匹配 | `safe` + `locked=false` | `risk.install-path-exact` |
| 6 | 其余启发式命中 | `caution` + `locked=false` | `risk.heuristic-other` |

**默认勾选规则**：`selected = (risk == safe) && !locked && !matched_protected_publisher && !matched_user_exclusion`（AC-05-2、AC-05-3；与 `docs/DATA-MODEL.md` §3.4 同式，`protected_hit` 与 `matched_protected_publisher` 都通过 `locked` 置位，故简化式即 `safe && !locked`）。

**确认阶梯（B-05 已闭环，删除 `critical && locked` 的旧表述）**：

- `locked == true` 的项属「禁止级」：不可勾选、不可执行，只能查看原因（`docs/UI-UX-SPEC.md` §5.2），因此**不存在**「`critical && locked` 走等级 3 确认」这条路。
- 等级 3（输入名称精确匹配）适用于 `critical && !locked`、删除服务/驱动/系统级 COM、驱动需重启；等级 2 适用于 `caution` 勾选与批量强制删除；等级 1 适用于一般卸载与单个启动项删除（PRD NFR-04、`docs/UI-UX-SPEC.md` §5.2）。
- `partial_path` 条目（`resolved=false`）不进入默认勾选集合，按 D7 生成 `CleanupItem{selected:false}` 且 `risk >= caution`，人工勾选后走等级 2/3 确认（§9.4、`docs/DATA-MODEL.md` §4.2）。**落位裁定（2026-12-31）**：该 `risk >= caution` 与默认 `selected:false` 由扫描/记录解析阶段写入（T09/T10 构造 `CleanupItem` 时），**不在 T08 的 core 规则基座补字段**；对应 TC 已由 QA 在 `docs/QA-PLAN.md` §6.5 登记为 `TC-LEFTOVER-013`（`docs/IMPLEMENTATION-SPEC.md` §9.1、`docs/TASKS.md:78-79`）。

### 8.2 保护白名单 / 黑名单（`policy/protected.rs`）

| 类别 | 内容 | 处置 |
| --- | --- | --- |
| 受保护目录（前缀匹配，规范化后） | `%WINDIR%`（含 `System32`、`SysWOW64`、`WinSxS`、`Installer`、`Fonts`）、`%ProgramFiles%\Common Files`、`%ProgramFiles%\WindowsApps`、`%ProgramFiles(x86)%\Common Files`、`%ProgramData%\Microsoft`、`%SystemDrive%\$Recycle.Bin`、`%SystemDrive%\Boot`、`%SystemDrive%\Recovery`、`%SystemDrive%\Users\Default` | 无论来源，`critical` + `locked`；仅允许删除**本应用创建的子项**（白名单内显式例外表，如 `Windows\Temp\<app-owned>` 仍为 `caution`） |
| 受保护注册表分支 | `HKLM\SYSTEM`（除 `CurrentControlSet\Services\<目标服务>`）、`HKLM\SAM`、`HKLM\SECURITY`、`HKLM\BCD00000000`、`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion`（除目标项）、`HKCR` 顶层根键本身 | `critical` + `locked` |
| 受保护发布者 | `Microsoft Corporation`、`Microsoft Windows`、`Microsoft® Windows®`（归一化后匹配）且分组为 `System` 的条目 | 提供者级黑名单：其残留项默认不勾选 |
| 受保护进程 | `System`、`smss.exe`、`csrss.exe`、`wininit.exe`、`services.exe`、`lsass.exe`、`winlogon.exe`、`MsMpEng.exe`、`SystemSettings.exe` | 永不终止；命中时提示「系统进程，不可终止」 |
| 受保护服务 | `RpcSs`、`DcomLaunch`、`gpsvc`、`WinDefend`、`Schedule`、`EventLog`、`wuauserv`、`TrustedInstaller`、`BFE`、`Dhcp`、`Dnscache` | 删除请求直接拒绝并记 Error 日志 |
| 用户排除列表 | `AppConfig.exclusions.{paths, publishers, key_patterns}` | 命中即 `locked` |

保护表以常量数组内置（随版本发布），用户排除列表叠加；**不允许用户解除内置白名单**（PRD NFR-04）。

### 8.3 路径规范化与重解析点防护

1. `GetFullPathNameW` 得到绝对路径；`GetLongPathNameW` 展开 8.3 短名；超过 `MAX_PATH` 时加 `\\?\` 前缀。
2. 拒绝含 `..` 逃逸、保留设备名（`CON`、`NUL`、`COM1`…）、ADS 流名（含 `:` 的非盘符位置）、以及空路径。
3. 逐级向上检查每一级目录的 `FILE_ATTRIBUTE_REPARSE_POINT`：命中 junction/symlink/mount point → **不跟随**；若目标是删除该重解析点本身，走 `DeleteFileW`/`RemoveDirectoryW`（不进入目标），标记 `caution`；若目标在其目标目录内 → 拒绝（防穿越，`policy.path-traversal`）。
4. `GetFinalPathNameByHandleW` 解析最终路径用于白名单复核（防止长路径/映射盘绕过）；`GetVolumePathNameW` 确认同卷。
5. 删除前 `GetFileAttributesW` 复核存在性与属性：`FILE_ATTRIBUTE_SYSTEM`/`HIDDEN`/`READONLY` 需先显式清属性并在日志记录；不存在 → 记 `not-found` 视为成功（幂等，NFR-07）。

**分层归属（E-11 裁定）**：第 2 步与第 1 步的纯词法部分落在 core 的 `SafePath::new`（无 I/O，可单测）；第 1 步的 `GetLongPathNameW`/长路径前缀、第 3 步的重解析点逐级检查、第 4 步的 `GetFinalPathNameByHandleW` 与同卷校验、第 5 步的属性复核落在 platform 的 `WinSafePath::verify`（每次写前执行，不缓存结论）。

### 8.4 执行前复核与备份

- **存在性复核**：执行队列前重新检查每个条目的存在性、类型与是否被替换为不同实体（比对大小与时间戳，若不符则跳过并记 Warn `policy.changed-since-review`）。
- **注册表备份**：删除键前用系统 `reg.exe export <key> <file> /y`（`CreateProcessW` 调起，参数固定模板、路径引号包裹）或自写 `.reg` 文本导出（UTF-16LE，遵循 `Windows Registry Editor Version 5.00` 头）。**不使用 `RegSaveKeyExW`**：它需 `SeBackupPrivilege` / `SeRestorePrivilege` 且产出 hive 片段（不可读、普通用户无法自助恢复），与 ADR-008 的「人工可读、可双击恢复」目标冲突。备份写入**数据根下的** `backups\<session>\<seq>-<sha256 前 8 位>.reg`（安装模式 = `%LOCALAPPDATA%\rust-uninstaller\backups\`，便携模式 = `<exe_dir>\data\backups\`，命名算法见 §15.4；**不得硬编码 `%LOCALAPPDATA%`**，否则便携模式会写到系统盘用户目录，违背零例外与「数据随程序目录」约束）；**备份失败即中止该分支删除**（PRD FR-05 异常分支）。
- **隔离区（可选）**：`AppConfig.cleanup.quarantine_files=true` 时，删除前将文本/小文件（≤8MB）移动到 `quarantine\<session>\`（同卷 `MoveFileExW` 无需复制）；**跨卷情形**（便携模式数据根在 U 盘而目标在系统盘）`MoveFileExW` 会失败，此时回退为「复制 + 校验大小/哈希一致 + 删除源」三步并在日志记 Warn `quarantine.cross_volume_copy`；复制失败则不删除该文件（保守失败）。默认关闭，保留 7 天或最近 10 份会话（见 `docs/DATA-MODEL.md` §7）。
- **审计**：每次操作产生 `UninstallLogEntry`（`seq`、时间、操作、目标、结果、错误码、解释），同时写入内存日志与 SQLite `uninstall_log_entries`。

---

## 9. 关键子系统设计

### 9.1 扫描管线（FR-01 / NFR-01）

**性能口径（与 PRD 修订后口径逐字一致）**

| 指标 | 口径 | 说明 |
| --- | --- | --- |
| 万级条目 ≤3s | **阶段 A（注册表 / MSI / Appx 枚举）+ 列表可交互**，在**缓存预热后**测量 P95 | 大小估算与图标属阶段 B，不计入该 3s；阶段 A 结束即首屏可用 |
| 冷启动 ≤2s | **仅当 `cache.db` 存在且 `apps_cache` 可命中时** | 首帧只读 `apps_cache` 必要列（不解析 `payload_json` 全量）→ 立即渲染 → 后台再校验指纹并刷新 |
| 首次无缓存启动 ≤8s | 无 `apps_cache` 可用时的兜底目标 | 首屏先出空态骨架，阶段 A 分批回填 |
| 阶段 B | **异步、不设硬截止**，完成后持久化进 `apps_cache` | 后续启动直接命中缓存（阶段 B 结果） |
| 图标 | **仅可视区懒加载**，内存 LRU 上限 **64MB**，磁盘缓存总量上限 50MB | 见 `docs/DATA-MODEL.md` §7 |
| `ScanEvent` 分批 | 首批 ≤200 条，后续每批 ≤500 条 | UI 每帧 `try_recv()` 全部待处理事件后**只调用一次** `request_repaint()`（见 §5.2） |

**阶段 A（首屏；目标：阶段 A 自身 P95 ≤3s，含 UI 启动的冷启动 ≤2s）**
1. `AppSourceProvider::scan_registry_views()` 并行枚举 3 个视图（每视图独立 `std::thread`，共 3 个视图线程 + 1 个协调线程上限）；每个键只读必要值（不读图标、不算目录大小），**用 `RegQueryInfoKeyW` 预取子键数/值数以避免逐键重复探测**。
2. `scan_msi_products()` 补齐 `WindowsInstaller` 条目（仅补充缺失字段）；与 Store 各自设 3s 超时，超时则先展示其余分组并**异步补齐**（`ScanEvent::Batch` 补发）。
3. `scan_store_packages()` 仅在 `capabilities.store_apps == true` 时执行；Win8+ 走 `PackageManager`，3s 内未返回则先展示其余三组并异步补齐。
4. `ScanService` 归一化（`normalize` 小写、去首尾空白、全角转半角、去零宽字符、折叠连续空白）→ `DedupKey` 去重 → 分组（`Apps`/`System`/`Hidden`/`Store`）→ 首发批发 `ScanEvent::Batch`（≤200 条），后续每批 ≤500 条。
5. 分组归属规则：`SystemComponent=1` 或 `ParentKeyName` 非空或发布者为 Microsoft 且 `ReleaseType` 含 Update/Hotfix/ServicePack → `System`；`SystemComponent=1` 且无 `UninstallString`/`NoRemove=1` → `Hidden`；Appx 包 → `Store`；其余 `Apps`（规则与冲突优先级见 `docs/DATA-MODEL.md` §3.2）。

**阶段 B（后台补齐，与阶段 A 解耦）**
- 大小估算：每 app 一个 job（`InstallLocation` 递归求和，深度上限 8、条目上限 50_000、单次预算 2s、超限即停并标 `size_is_estimated=true`）；结果经 `SizeUpdated` 回传并写回 `apps_cache`。
- 图标：仅当行进入可视区（虚拟滚动回调）才入队 → 避免 10k 图标预取导致内存/耗时爆炸（NFR-01 常驻内存 ≤300MB；内存 LRU ≤64MB）。
- `recent_install`（安装日期 ≤30 天）纯计算，阶段 A 完成。

**增量刷新**：`incremental_refresh(app_ids)` 只重读受影响来源键并替换列表行（按稳定 `AppId` 定位），不重建全表（AC-01-3）。

**降级**：单个键读取失败只影响该键（`try/catch_unwind` + `Result` 双保险），记 Warn 并继续；`ERROR_ACCESS_DENIED` 记 `limited_access=true` 触发 `permission-banner`。

### 9.2 卸载编排与状态机（FR-04 / FR-05 / FR-06 / FR-07）

状态机（`session/state.rs`，合法迁移固定）：

```text
Idle → ProcessCheck → RunningUninstaller → Scanning → Review → Deleting → (RebootPending) → Done
                  ↘（强制卸载/无卸载器）──────────────────↗                         ↘ Failed
任意阶段 → Cancelled（保留已完成动作摘要）
```

| 阶段 | 行为 | 失败/异常处理 |
| --- | --- | --- |
| `ProcessCheck` | 用 `RestartManager` 找出与目标 `install_location` / 卸载命令相关的占用进程（PRD FR-04 规则 3） | 展示进程名+PID，提供「终止并继续 / 跳过相关项 / 取消」 |
| `RunningUninstaller` | 按 §6.2 顺序选择命令；`JobSupervisor::spawn`；UI 显示 `wizard-progress` + 倒计时 | 超时 → `NeedsDecision(Timeout)` 三选项（**D7：默认「暂停等待用户选择」**，不自动终止卸载器、破坏性按钮不默认聚焦，见 §5.4 序号 4）；命令缺失 → 直接转 `Scanning` 并提示；非 0 退出 → 仍转 `Scanning` |
| `Scanning` | `ResidueEngine::collect`：追踪数据 + 启发式，合并去重 | 无残留也进入 `Review`（显示空结果与提示） |
| `Review` | `CleanupPlanner::build_review_tree` + `default_selection`；支持 XML 导出 | 用户取消 → `Cancelled` |
| `Deleting` | 按固定阶段序执行（见下），每项产生日志 | 权限拒绝 → 尝试延迟删除（`failed-access-denied`）；备份失败 → 中止注册表分支 |
| `RebootPending` | 存在延迟删除项时置位；展示 `pending-delete-panel` | — |
| `Done` | 生成摘要（成功/失败/跳过/需重启计数） | 增量刷新列表（AC-01-3） |

**删除阶段固定顺序**：`unpin` → 服务停止/删除 → 注册表 `.reg` 备份 → 注册表键/值删除 → 文件/目录删除（自底向上） → 延迟删除登记。顺序不可由 UI 调整（ADR-009）。

`skipped-by-user`：复核窗口取消勾选的项不进入计划，但写入日志（AC-04-1）。

### 9.3 延迟删除（PRD Q-01 / R-04 结论）

**问题**：`MOVEFILE_DELAY_UNTIL_REBOOT` / `PendingFileRenameOperations` 由 `Smss.exe` 在启动早期顺序处理，稳定可靠的只有**单文件删除/重命名**；非空目录需自行保证「子项先删、目录最后删」，目录符号链接与 junction 的语义在不同版本上不一致（可能删链接、也可能作用于目标），且**无执行回执**（失败静默）。

**设计结论（三层）**：

1. **文件级登记（仅安装模式）**：对每个无法立即删除的**文件**调用 `MoveFileExW(path, NULL, MOVEFILE_DELAY_UNTIL_REBOOT)`（路径加 `\\?\` 前缀，按「深路径优先」顺序调用，保证子文件先于父目录处理）。该 API 会写 `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\PendingFileRenameOperations`，**便携模式禁用**（D6 零例外）：便携模式下所有文件与目录一律写入自有 `pending_deletes` 队列（`native_registered = 0`），不发生任何注册表写入。
2. **目录不自依赖原生机制**：目录不单独登记为延迟删除，而是写入自有队列 `pending_deletes`（`kind=directory`, `state=queued`），由兜底执行器在重启后**自底向上删除空目录**（`RemoveDirectoryW`，失败即保留）。
3. **兜底执行器 + 回执**：`\rust-uninstaller\PendingDeleteCleanup` 计划任务（`TASK_TRIGGER_BOOT`，`SYSTEM`）运行 `rust-uninstaller.exe /internal:pending-cleanup`：
   - 读取 SQLite 队列中 `state IN ('queued','retried')` 的条目（严格校验路径仍在保护白名单外、且带 `session_id` 归属）；
   - 对重解析点：用 `CreateFileW(FILE_FLAG_BACKUP_SEMANTICS + FILE_FLAG_OPEN_REPARSE_POINT)` 打开后仅删除链接本身（`RemoveDirectoryW`），绝不递归目标；
   - 每条写回 `state=done|failed`、`last_error`、`attempts+1`、`completed_at`（**回执**）；
   - 全部处理完毕后 GUI 下次启动读取队列：仍失败项在 `pending-delete-panel` 展示并提供「重试 / 打开所在目录 / 打开日志」；
   - 若计划任务创建失败（策略禁用/权限不足），降级为「仅在下次启动时尝试」（仍可用，但需等待用户登录后由取证的 GUI 提权进程执行）。
   - **便携模式不注册该计划任务**（D6 零例外）：重启兜底降级为「下次登录后由本程序执行」，`pending-delete-panel` 明示「不承诺重启即完成」（PRD FR-12 规则 2、`docs/QA-PLAN.md` §6.14 TC-PORTABLE-006）；安装模式下受限失败时同样走该降级路径。

**幂等性**：原生登记的文件在兜底执行器再次遇到时已不存在 → 记 `not-found` 视为成功（NFR-07）。

### 9.4 Install Tracker（FR-10，ETW 优先 / minifilter 条件化，PRD Q-02、Q-05、R-02）

**主方案：ETW 实时会话**

1. 会话启动：`StartTraceW(KERNEL_LOGGER_NAME 不在使用；使用自有会话名 rust-uninstaller-trace-<pid>)` + `EVENT_TRACE_REAL_TIME_MODE`；`EnableTraceEx2` 开启 `Microsoft-Windows-Kernel-File`（启用文件名关键字）与 `Microsoft-Windows-Kernel-Registry`。
2. Windows 版本差异（Q-02 结论）：
   - **Win8 / 8.1 / 10 / 11**：两个现代提供者可用，文件创建/写入/重命名/删除与注册表键创建/写入/删除/重命名事件可解析。
   - **Win7**：现代提供者字段覆盖不足，需退化为 `NT Kernel Logger`（`KERNEL_LOGGER_NAME`）独占会话 + `EVENT_TRACE_FLAG_FILE_IO`/`EVENT_TRACE_FLAG_REGISTRY`。该会话**全系统唯一**：若已被其他工具（如进程监视器）占用，`StartTraceW` 返回 `ERROR_ALREADY_EXISTS` → 无法追踪，明确提示「当前系统上追踪不可用（会话被占用）」，不静默降级为「看似成功」。覆盖率不足时 `TraceSession.degraded = true` 且 `degradations` 记录 `IncompleteFields(OsVersion)`，界面显示「追踪可能不完整」（AC-10-3、R-06）。
3. 路径重构：文件事件含文件对象与（启用文件名关键字时）路径字段；无路径字段时记 `partial_path` 并使用「父进程工作目录 + 相对名」推测，无法确定者标记 `Resolved::Unresolved`（`resolved=false`）。此类条目**不进入默认勾选集合**，但按 D7 仍以 `CleanupItem{selected:false}`、`risk >= caution` 进入清理清单（`docs/DATA-MODEL.md` §4.2），人工勾选后按 §8.1 确认阶梯（等级 2/3）执行，未勾选则不删除。
4. 进程树过滤：以 `StartTraceW` 前记录的安装器 PID+创建时间为根，事件按 `EventHeader.ProcessId` 归属并用 `Toolhelp32` 父链扩展（嵌套安装器、`msiexec` 子进程）；PID 复用通过创建时间校验排除。
5. 会话与嵌套合并：所有子进程事件写入同一 `session_id`，`parent_id` 指向派生出该进程的 `Create` 事件记录（`role=child_installer`）；同一 `session_id` 支持追加（`appended_to` 链，见 `docs/DATA-MODEL.md` §2.6），不产生重复条目（AC-10-2）。
6. 持久化：JSONL 追加写（`trace/<session_id>.jsonl`）+ 会话元数据入 SQLite `trace_sessions`/`trace_records`（批量事务，每 500 条或每 2s flush）。
7. 关联与标记：会话结束后按进程根路径/安装目录/新增卸载键匹配应用，写 `trace_sessions.app_id`；`InstalledApp.traced = true`（FR-01 输出契约）。

**为什么默认不用内核驱动（ADR-002）**

- 内核驱动需 EV 签名 + WHQL/兼容性验证，且默认加载即意味着全系统文件系统路径上的稳定性和 BSOD 风险（R-02 高×严重）；
- ETW 属系统内置，无需驱动安装即可覆盖绝大多数安装行为（用户态安装器的文件/注册表改动）；
- ETW 的唯一硬缺口是「安装器要求重启后继续写」与部分高权限服务安装路径，这部分用 `pending` 会话续接 + `appended_to` 追加弥补；
- 因此 minifilter（`crates/uninstaller-driver`）作为 **P3 条件能力**：仅当具备签名证书、完成多版本兼容验证与 BSOD 应急卸载路径时，作为 `TraceProvider` 的增强实现（`TraceEnhancer` trait）启用；不可用时不尝试加载，直接回退 ETW 并提示。

### 9.5 启动项管理（FR-11）

- 聚合顺序：Run/RunOnce（HKLM/HKCU，含 Wow6432Node）→ 启动文件夹（`FOLDERID_CommonStartup`、`FOLDERID_Startup`）→ 任务计划（登录/启动/会话状态触发）→ UWP 探测（§6.5，尽力而为）。
- 启用/禁用：**以 `StartupApproved\{Run,Run32,StartupFolder,StartupFolder32}` 的 `REG_BINARY` 首字节为准**（`0x02` 启用、`0x03` 禁用），与 Win8+ 任务管理器「启动」页同源，保证 AC-11-1 一致性。**写入失败或无该键时**（Win7、或从未被任务管理器管理过的项）：
  - Win8+：新建 `StartupApproved` 键并写入 `0x03` + 8 字节零；
  - **Win7**：系统无任务管理器启动页，无 `StartupApproved` 机制 → 采用「记录到本产品自有存储 `startup_disabled`（SQLite）+ 从 Run 键移出到自有备份键 `HKCU\Software\rust-uninstaller\DisabledStartup`」的方式，并在界面明示「此系统版本无系统级启停，禁用由本工具托管」。该差异**已由 PRD FR-11 规则 3 与 AC-11-1 裁定**（`docs/PRD.md` 修订 1；技术复核编号 F-02，见 §14），能力探测判定见 §15.5（`StartupApproved` 行：Win7 走 `ToolManaged`）。
- 任务计划项启用/禁用：`IRegisteredTask::put_Enabled`（无需重启，与任务计划程序状态一致）。
- 删除前二次确认（AC-11-4）；无权限写 HKLM 时标记 `limited=true` 并提示提权（FR-13）。
- 命令行解析失败（如值数据为 `REG_EXPAND_SZ` 内含未展开变量）时显示原文，不做静默丢弃（PRD FR-11 异常分支）。

### 9.6 配置与存储

**路径解析（`config/paths.rs`，M1 即按相对路径设计，对应 FR-12）**

| 运行形态 | 探测方式 | 配置与数据位置 |
| --- | --- | --- |
| 便携模式 | 可执行文件同级存在 `portable.flag` 或同级存在 `data/` 且进程非管理员 `asInvoker` | `<exe_dir>\data\config.json`、`<exe_dir>\data\cache.db`、`<exe_dir>\data\logs\`、`<exe_dir>\data\icons\`、`<exe_dir>\data\trace\` —— **全部相对路径** |
| 安装模式 | 默认 | `%APPDATA%\rust-uninstaller\config.json`；`%LOCALAPPDATA%\rust-uninstaller\{cache.db,logs,icons,backups,quarantine,trace}` |
| 只读目录 | 便携模式写入探测失败（`ERROR_ACCESS_DENIED`/`ERROR_WRITE_PROTECT`） | 内存运行，配置变更不落盘，退出时提示未保存（AC-12-4） |

- `config.json` **不写入任何绝对路径**（尤其不写盘符），从而「更换盘符后偏好保留」（AC-12-2）；备份/日志路径由运行时基于数据根计算。
- 便携模式不写 `HKCU`/`HKLM`、不注册服务/右键、禁用 `/uninstall_service`（FR-12 规则 1、2）。

**SQLite（`bundled`）**
- 单文件 `cache.db`（安装模式在 `%LOCALAPPDATA%`、便携模式在 `<exe_dir>\data\`）。打开后依次执行：`PRAGMA journal_mode=WAL` → **读取 `PRAGMA journal_mode` 的实际返回值**（不是假设成功）；`synchronous=NORMAL`、`foreign_keys=ON`、`busy_timeout=5000`。
- **journal 模式回退（便携介质）**：若实际返回值不是 `wal`（FAT32 / exFAT / 部分 SMB 共享不支持共享内存与 WAL），自动执行 `PRAGMA journal_mode=DELETE` 并记 Info `db.journal_fallback`（含介质与最终模式），后续流程不受影响。
- **多进程并发**：SYSTEM 身份的重启兜底任务（`/internal:pending-cleanup`）与 GUI 可能**同时打开同一个 `cache.db`**。因此：固定 `PRAGMA busy_timeout = 5000`（等待而非立即 `SQLITE_BUSY`）；所有写入一律在事务内完成；状态写入用 `INSERT OR REPLACE`（配合主键）保证**幂等**（重复执行不产生重复行、不改变终态）；读端遇 `SQLITE_BUSY` 重试 3 次并退避 50/100/200ms，仍失败则呈现「另一个实例正在写入」提示而非崩溃。
- 表结构、索引与迁移见 `docs/DATA-MODEL.md` §6；迁移以 `PRAGMA user_version` 递增，迁移脚本内联为 `&[(u32, &str)]` 常量数组，启动时在事务内顺序执行。
- 单线程 `DbActor` 独占连接（§5.1），写入批量事务（追踪记录 500 条/批，日志 200 条/批）。
- **缓存失效**：`apps_cache` 记录 `scanned_at` 与 `source_fingerprint`（各来源键数量 + 目标机 `MachineGuid` + 应用版本）；启动时若指纹不符或 TTL（7 天）超期则丢弃并重扫；F5 始终全量重扫。
- 损坏恢复：`config.json` 解析失败 → 重命名为 `config.corrupt.<ts>.json` 并写默认配置 + Warn 日志（PRD FR-09 异常分支、NFR-07）；`cache.db` 打开失败 → 重命名后重建（缓存非权威数据，可丢弃）。

### 9.7 错误处理与可观测性

**错误分层（`thiserror`）**

```text
CoreError
├── ConfigError        (Io, Parse, InvalidLanguage, SchemaTooNew)
├── ScanError          (SourceDegraded, Encoding, AccessDenied, Cancelled)
├── PolicyError        (ProtectedPath, TraversalDetected, ProtectedPublisher, BackupFailed)
├── ExecError          (CommandMissing, ParseFailed, Timeout, SpawnFailed, NonZeroExit)
├── OpError            (AccessDenied, SharingViolation, NotFound, AlreadyExists, ServiceRunning, UnsupportedOs)
└── ExportError        (Io, Encoding, DiskFull)
```

每个错误携带 `code: ErrorCode`（稳定字符串 + 十六进制 `0x` HRESULT/`GetLastError` 原值）、`op`（操作）、`target`（对象）、`hint`（建议动作）。UI 只展示 `op + target + 人话说明 + hint`，错误码同时在日志与详情区可查（PRD FR-13 规则 4、NFR-05「不展示裸错误码」）。

**关键错误码映射（示例，完整表在 `errors.rs` 中作为常量表）**

| 错误码 | 来源 | UI 文案要点 | 建议动作 |
| --- | --- | --- | --- |
| `E_ACCESS_DENIED(0x80070005)` | `OpenProcess`/`RegSetValue`/`DeleteFile` | 「操作被系统拒绝访问」 | 「以管理员身份运行 / 切换标准安装模式」 |
| `E_SHARING_VIOLATION(0x80070020)` | `DeleteFile`/`CreateFile` | 「文件被其他程序占用」 | 「终止占用进程后重试，或加入重启延迟删除」 |
| `E_SERVICE_RUNNING(0x80070426)`/`0x00000426` | `ControlService` | 「服务正在运行，无法删除」 | 「先停止服务，或重启后完成」 |
| `E_CANCELLED(0x800704C7)` | `ShellExecuteExW(runas)` | 「已取消管理员授权」 | 「保持只读模式，或重新以管理员身份启动」 |
| `E_ALREADY_EXISTS(0x800700B7)` | `StartTraceW` | 「系统追踪会话被其他工具占用」 | 「关闭其他追踪工具后重试」 |
| `E_UNSUPPORTED_OS(0x80070032)` | 能力探测 | 「当前系统版本不支持该功能」 | 「查看支持矩阵（NFR-02）」 |

**panic 隔离与崩溃日志**：`std::panic::set_hook` 写 `logs/crash.<ts>.log`（含 `VERSION`/build、OS 版本、阶段、最近 50 条日志）；所有工作线程任务在 `catch_unwind` 内执行，panic 转 `TaskSummary::Failed` 而非终止进程（NFR-07「崩溃隔离」）；UI 线程 fuse：`eframe` 主循环内 `catch_unwind` 包裹更新逻辑，捕获后切到错误态视图并提供「保存日志 / 重启」。可选 `MiniDumpWriteDump`（`dbghelp`）本地转储，默认关闭（避免额外体积与隐私顾虑）。

**日志**：`tracing` 结构化字段（`task`、`op`、`target`、`result`、`code`、`session`），按 `AppConfig.logging.level` 过滤（默认 Info）；轮转按大小（≤8MB/文件）+ 保留最近 N 个会话（默认 10，可配置，NFR-07）；日志目录 `logs\`。**脱敏**（R-12）：命令行中 `password|passwd|pwd|token|key|licen[cs]e|serial` 等参数值替换为 `***`；用户名在路径中替换为 `%USER%`；不记录目标应用的 `UninstallString` 明文到 HTML 导出；不记录窗口标题。

**可诊断信息**：`log-viewer` 顶部固定显示 `V0.1.0· build 2612301639`、OS 版本与架构、运行模式（安装/便携、是否提权）、能力探测结果（含降级项），与 PRD FR-08 规则 3 一致。

---

## 10. 关键调用时序

### 10.1 冷启动与扫描（M1 主路径）

```mermaid
sequenceDiagram
    autonumber
    participant Main as main.rs
    participant CLI as cli.rs
    participant SI as single_instance.rs
    participant App as "app.rs（UI 线程）"
    participant Scan as ScanService (worker)
    participant Src as "AppSourceProvider（platform）"
    participant Pol as PolicyGateway
    participant DB as DbSink
    participant Icon as IconWorker

    Main->>CLI: parse(args)
    CLI-->>Main: CliCommand (默认 OpenMain)
    Main->>SI: acquire(pipe_name)
    alt 已有实例
        SI-->>Main: Forwarded
        Main-->>Main: 转发参数并 exit 0
    else 首个实例
        SI-->>Main: FirstInstance
        Main->>App: eframe::run_native(AppState)
        App->>DB: enqueue(LoadCache, LoadSettings)
        DB-->>App: cached apps + AppConfig
        App->>App: 首屏渲染（缓存或空态）
        App->>Scan: spawn(full_scan, cancel_token)
        Scan->>Src: scan_registry_views() / scan_msi_products()
        Src-->>Scan: Vec<RawAppRecord>
        Scan->>Pol: classify(group_hint)
        Pol-->>Scan: AppGroup + flags
        Scan->>Scan: normalize + dedup + 分组
        Scan-->>App: ScanEvent::Batch(首批)
        App->>App: request_repaint()（列表可见）
        Scan->>Scan: 阶段 B: 大小估算分片
        Scan-->>App: ScanEvent::SizeUpdated / Progress
        Scan-->>Icon: enqueue(icon_spec)（可视区行）
        Icon->>Src: extract_icon(spec)
        Src-->>Icon: IconData
        Icon-->>App: ScanEvent::IconReady
        Scan->>DB: enqueue(UpsertApps)
        Scan-->>App: ScanEvent::Finished(total, elapsed_ms)
    end
```

### 10.2 卸载向导（FR-04 / FR-05 主流程）

```mermaid
sequenceDiagram
    autonumber
    participant UI as wizard.rs
    participant Orch as UninstallOrchestrator
    participant Proc as ProcessProvider
    participant Job as JobSupervisor
    participant Res as ResidueEngine
    participant Plan as CleanupPlanner
    participant Gate as PolicyGateway
    participant Ops as ProtectedOps
    participant DB as DbSink

    UI->>Orch: start(app_ids)
    Orch->>Proc: who_locks(install_location + targets)
    Proc-->>Orch: Vec<LockInfo>
    alt 存在占用进程
        Orch-->>UI: NeedsDecision(OccupiedProcesses)
        UI-->>Orch: Terminate / Skip / Cancel
    end
    Orch->>Job: spawn(parsed uninstall command, timeout)
    Job-->>UI: TaskEvent::Progress + 倒计时
    alt 超时
        Job-->>Orch: Timeout
        Orch-->>UI: NeedsDecision(TimeoutChoice)
        UI-->>Orch: Wait / Terminate / ForceRemoval
    end
    Job-->>Orch: RunOutcome(exit_code, job_terminated)
    Orch->>Res: collect(app, trace_session)
    Res->>Gate: classify(item)
    Gate-->>Res: RiskVerdict(risk, locked, rule_id)
    Res->>Res: merge_dedup(traced + heuristic)
    Res-->>Orch: Vec<CleanupItem>
    Orch->>Plan: build_review_tree / default_selection
    Plan-->>UI: ReviewTree + Selection(safe only)
    UI->>UI: 用户复核（可导出 XML）
    UI->>Orch: confirm(selection)
    Orch->>Plan: build_plan(selection)
    loop 每个阶段（unpin → service → reg backup → reg delete → file delete）
        Orch->>Gate: precheck(op)
        Gate-->>Orch: Ok / PolicyError
        Orch->>Ops: execute(op)
        Ops-->>Orch: OpOutcome(ok | error_code)
        Ops-->>DB: insert UninstallLogEntry
        Ops-->>UI: TaskEvent::ItemResult（节流 ≤10Hz）
    end
    alt 文件被占用或访问被拒绝
        Orch->>Ops: schedule_pending_delete(entries)
        Ops-->>DB: insert PendingDeleteEntry(state=queued)
        Ops->>Ops: MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT) 仅文件
        Orch->>Orch: state = RebootPending
    end
    Orch-->>UI: TaskSummary(ok, failed, skipped, reboot_required)
    UI->>Orch: refresh_affected_apps()
```

### 10.3 重启后延迟删除复核（§9.3）

```mermaid
sequenceDiagram
    autonumber
    participant Task as "计划任务 PendingDeleteCleanup（SYSTEM）"
    participant Bin as "rust-uninstaller.exe /internal:pending-cleanup"
    participant Pending as pending_delete.rs
    participant Gate as PolicyGateway
    participant FS as FileSystem
    participant DB as SQLite pending_deletes

    Task->>Bin: 启动（TASK_TRIGGER_BOOT, SYSTEM）
    Bin->>DB: SELECT * WHERE state IN ('queued','retried')
    loop 每条待处理项
        Bin->>Gate: precheck(path)（仍须通过白名单/穿越校验）
        alt 被保护或非法
            Bin->>DB: state=failed, last_error=PolicyError
        else 合法
            Bin->>FS: 重解析点? 仅删链接 : RemoveDirectoryW / DeleteFileW
            FS-->>Bin: Ok / 错误码
            Bin->>DB: state=done|failed, attempts+1, completed_at
        end
    end
    Note over Task,DB: 回执留在队列；下次 GUI 启动读取并展示 pending-delete-panel
```

### 10.4 安装追踪会话（FR-10，ETW）

```mermaid
sequenceDiagram
    autonumber
    participant Entry as trace-install-dialog / cli / tray
    participant Ts as TraceService
    participant Etw as "TraceProvider（ETW）"
    participant Job as JobSupervisor
    participant Res as resolve.rs
    participant Store as JSONL + SQLite

    Entry->>Ts: begin(setup_path, log_path?)
    Ts->>Etw: start_session(scope)
    alt 会话被占用或权限不足
        Etw-->>Ts: Err(AlreadyExists | AccessDenied)
        Ts-->>Entry: 降级提示（追踪不可用，不启动安装）
    else 成功
        Etw-->>Ts: TraceSession(id, degraded?)
        Ts->>Job: spawn(setup, assigned to Job)
        loop 事件循环（ProcessTrace 线程）
            Etw-->>Res: EVENT_RECORD
            Res->>Res: PID+创建时间校验 → 进程树归属
            Res->>Res: 文件/注册表事件 → 路径重构（partial 标记）
            Res-->>Store: TraceRecord(JSONL 追加 + 批量事务)
        end
        Job-->>Ts: 安装器退出
        Ts->>Etw: stop()
        Ts->>Ts: link_to_app（按卸载键/安装目录匹配）
        Ts-->>Entry: Traced=true + 记录数 + 降级项
    end
```

---

## 11. 架构决策记录（ADR）

### ADR-001 纯 Rust 原生 egui/eframe，而非 Tauri/WebView

- **背景**：需在 Win7~Win11 全版本原生运行、单二进制分发、万级列表 60fps 级滚动、无外部运行时。
- **决策**：`eframe`（egui 立即模式 GUI）；全部逻辑与 UI 同语言同进程，无 IPC 与 JS 桥。
- **渲染后端（M1 前的关键修订）**：`eframe 0.38` 默认特性已包含 `wgpu`（约 0.38 起 `glow` 不再默认）。**必须显式改为**
  `eframe = { version = "0.38", default-features = false, features = ["glow", "accesskit", "default_fonts", "links", "system_fonts"] }`。
  理由：`wgpu` 在 Windows 走 DX12/Vulkan，**Win7 无可用后端**，会直接违反「Win7 支持」与 ADR-001 自身前提。
- **Win7 / 旧驱动约束**：`glow` 走 OpenGL，需 **OpenGL ≥ 2.0**；在 GL 1.1（部分远程桌面会话、无厂商显卡驱动的虚拟机）环境下启动会失败。此时必须给出**明确错误界面**（说明「图形驱动不支持 OpenGL 2.0」+ 建议：安装/更新显卡驱动、改用本机会话、或在不含 GUI 的环境使用 CLI 参数）而不是静默崩溃或白屏；该限制与降级提示写入 `docs/RISKS.md` 新增条目（R-13，由 PM/工程师登记）。
- **工具链（D2 已裁决）**：`eframe 0.38.1` 的 MSRV 为 1.95、`windows 0.101` 为 1.85（二者取高者 1.95）；用户裁决 **D2** 将本仓库 MSRV 修订为 **1.99**（本机实测 `rustc 1.99.0`），故 `rust-toolchain.toml` 固定 `channel = "1.99"`、`Cargo.toml` 写 `rust-version = "1.99"`（`docs/ARCHITECTURE.md` §15.2）。
- **备选**：（a）Tauri（WebView2：Win7 与精简系统缺失 WebView2 运行库，且违背「无 WebView」边界）；（b）原生 Win32/WinUI via `windows` crate（开发效率与多语言/AccessKit 成本高）；（c）`iced`（保留模式，虚拟列表与即时搜索需更多样板）；（d）保留 `wgpu`（DX12/Vulkan 后端，Win7 不可用，否决）。
- **后果**：UI 需自行实现虚拟滚动、表格、主题 token（`egui_extras` 辅助）；无障碍依赖 egui 的 AccessKit 集成，能力弱于原生 UIA 完备实现（记为已知限制，见 `docs/RISKS.md` R-07 相邻议题）；GL 1.1 环境需在启动早期做能力探测（`glGetString(GL_VERSION)` 解析）并给出可读错误。

### ADR-002 Install Tracker 以 ETW 为主，minifilter 为 P3 条件能力

- **背景**：FR-10 需实时记录文件/注册表改动；内核驱动涉及签名、BSOD 与杀软误报（R-02 高×严重）。
- **决策**：用户态 ETW 实时会话为默认实现；minifilter 仅在满足签名/兼容/应急卸载条件时作为增强实现，通过 `TraceEnhancer` trait 可插拔。
- **备选**：前后快照对比（被 PRD FR-10 明确排除：无法捕捉瞬时文件、耗时且易漏）；内核驱动默认启用（风险不可接受）。
- **后果**：Win7 覆盖度不足需显式降级提示（Q-02）；内核能力推迟到 P3，不影响 v1.0 门槛。

### ADR-003 本地存储使用 SQLite（bundled）+ JSON/JSONL

- **背景**：需持久化万级应用缓存、追踪记录、卸载会话日志、延迟删除队列；便携模式要求单目录可搬迁；零外部依赖。
- **决策**：结构化与批量数据入 SQLite（`rusqlite` bundled，无系统 SQLite 依赖）；配置用 `config.json`（人工可读、可手工修复、便于便携）；追踪明细追加 JSONL。
- **备选**：纯 JSON（万级记录写放大、查询/增量更新困难）；纯 JSONL（无事务、无索引、并发写风险）；`sled`/`redb`（额外依赖与成熟度/工具链风险，且不便运维排查）。
- **后果**：需维护迁移脚本（`PRAGMA user_version`）；`bundled` 增加二进制体积约 1~2MB（可接受）。

### ADR-004 配置与数据路径全部相对化，M1 即按便携模式设计

- **背景**：FR-12 便携模式要求 U 盘换盘符后偏好保留（AC-12-2）；若 M5 才改造会产生返工（ROADMAP §1.3）。
- **决策**：`ConfigService` 以「数据根」抽象：安装模式为 `%APPDATA%`/`%LOCALAPPDATA%`，便携模式为 `<exe_dir>\data`；配置内**不落绝对路径**。
- **备选**：写注册表（违背便携「不写系统注册表」）；固定 `%APPDATA%`（便携模式失效）。
- **后果**：启动时需探测运行形态（标记文件 + 可写探测），探测结果需在 `portable-status-bar` 展示。

### ADR-005 单 UI 线程 + 工作线程池 + channel 事件流

- **背景**：NFR-01 要求交互流畅、主线程阻塞 ≤50ms；扫描/删除为阻塞式 Win32 调用。
- **决策**：UI 线程只消费事件与渲染；扫描/图标/执行/DB/ETW 各自线程；有界 channel + 节流 ≤10Hz；协作式取消。
- **备选**：`async`/`tokio`（Win32 阻塞调用仍需 `spawn_blocking`，且引入运行时复杂度与体积）；UI 线程内分帧执行（无法满足 UI 帧率与扫描截止时间）。
- **后果**：需自建任务注册表与取消令牌；线程间只传拥有所有权的数据（`Send`），不共享可变状态。

### ADR-006 提权边界：安装版长期提权与便携版零例外只读降级

- **背景**：FR-13 要求安装版 `requireAdministrator`、便携版最小权限；同时用户拒绝 UAC 时功能不崩溃。
- **决策（D5 方案 A + D6 便携零例外）**：安装版清单静态 `requireAdministrator`（用户拒绝 UAC 时 Windows 不创建进程，不存在「提权失败后降级运行」的中间态）；便携版 `asInvoker`，需管理员权限的动作在便携模式下**禁用并提示改用标准安装版**，**不做单动作提权写入**；不实现运行期降权。原 `/internal:apply-op` 提权子进程写路径按 **D6 废除**（相关 CLI 参数不提供，见 `docs/CLI-REFERENCE.md` §3.1）。
- **备选**：运行期降权（`CreateRestrictedToken` + `CreateProcessAsUserW` 稳定性差，见 §6.6）；全部操作要求管理员（违背 NFR-03 与便携模式定位）；便携版单动作提权子进程（**D6 明确排除**：便携零例外硬约束）。
- **后果**：需两条构建配置（不同 manifest，cargo feature `manifest-installed` / `manifest-portable`）；不存在提权代理面（无请求文件、无 schema/令牌校验，安全审查口径改为「不得存在任何提权写路径」）；只读降级只发生在 asInvoker 形态（便携版、非管理员组成员、策略禁止提权），见 §6.6 与 PRD AC-13-2。

### ADR-007 Clean-room 与依赖合规策略

- **背景**：NFR-08、R-08、R-10；参考产品为闭源商业软件。
- **决策**：不读取/反编译参考产品二进制与资源；不采用其文件格式与命名体系；依赖仅选 MIT/Apache-2.0/BSD 等宽松许可并纳入 `cargo-deny` 与 SBOM；禁止运行时下载执行代码（含自动更新逻辑）。
- **备选**：复用参考产品的导出格式以提高"兼容性"（违反 clean-room，且用户未要求格式兼容）。
- **后果**：文档与代码评审需检查命名/视觉近似；发布说明须包含非关联声明。

### ADR-008 注册表备份采用 `.reg` 导出，不做键级二进制快照

- **背景**：FR-05 规则 6、NFR-04「备份与回滚」；需人工可读、可双击恢复。
- **决策**：删除注册表键/值前用系统 `reg export` 等价方式导出 `.reg`（UTF-16LE，含键路径与值），存会话目录并在日志写路径；失败则中止该分支删除。
- **备选**：`RegSaveKeyEx`/`RegSaveKeyExW`（产生 hive 片段，需 `SeBackupPrivilege`/`SeRestorePrivilege`、不可读、普通用户难自助恢复，且恢复须 `RegRestoreKey`，与「双击即可恢复」冲突，不采用）；无备份（违反 NFR-04）。
- **后果**：`.reg` 中含完整键内容，需纳入"敏感文件"提示（R-12）；备份文件名 `<seq>-<sha256 前 8 位>.reg`，目录默认保留最近 10 个会话。

### ADR-009 清理执行严格串行且顺序固定

- **背景**：误删风险（R-01）主要来自「顺序错乱」（先删目录再删文件）、「未 unpin 就删快捷方式」（AC-06-3）、「未备份就删注册表」。
- **决策**：单执行线程 + 固定阶段序 `unpin → service → reg backup → reg delete → file delete → pending`；批量串行处理目标。
- **备选**：并行删除（提升吞吐但破坏顺序依赖、错误归因困难）。
- **后果**：大批量清理耗时更长，但可通过进度与取消满足体验要求；错误归因清晰可审计。

### ADR-010 能力探测优先于版本号判断

- **背景**：R-06（版本/ARM64 差异）、NFR-02；硬编码版本分支在 Win11 ARM64 模拟与累积更新下不可靠。
- **决策**：启动时探测（`PackageManager` 是否可用、`StartTraceW` 试探、任务计划 COM 是否可连接、`StartupApproved` 键是否存在、当前是否为管理员），结果入 `PlatformCapabilities`，UI 据此隐藏/禁用/标注。
- **备选**：`RtlGetVersion` 版本号比较（对累积更新与模拟环境脆弱）。
- **后果**：每个能力需有明确探测方法与失败降级路径；探测结果写入日志头部便于排障。

---

## 12. 构建、打包与发布架构

> M1 首日需要的具体模板（依赖表、`rust-toolchain.toml`、`Cargo.toml` 工作区、`build.rs` 契约、CI 矩阵）集中见 **§15 M1 启动基线**；本节只给发布层面的架构约束。

| 环节 | 方案 | 约束 |
| --- | --- | --- |
| 工具链 | `rust-toolchain.toml` 固定 `channel = "1.99"`（**D2 裁决**：`eframe 0.38.1` 的 MSRV 1.95、`windows 0.101` 的 MSRV 1.85，取高者后按裁决上修至 1.99；本机实测 `rustc 1.99.0`，见 §15.2），`components = ["rustfmt", "clippy", "rust-src"]`；target `i686-pc-windows-msvc`、`x86_64-pc-windows-msvc`（本机当前仅装 `x86_64-*`，需补装 `i686-pc-windows-msvc`）；`aarch64` 列为 P3 | README §构建与运行前置条件 |
| 链接 | MSVC 工具链 + Windows SDK；CRT 静态链接（`+crt-static`）以免目标机缺运行库（Win7 兼容） | Win7 需 `-C target-feature=+crt-static` 与 API 集兼容（避免仅 Win8+ 存在的导入） |
| 资源 | `build.rs`：读取 `VERSION` + 构建时间生成 `V0.1.0· build <yymmddhhmm>`（**D8/Q-08**：`VERSION` 为唯一来源，build 号通过 `BUILD_ID` 环境变量或构建时 UTC 时间**只注入** `APP_BUILD_ID`/`APP_VERSION`，**不回写** `VERSION`/`CHANGELOG.md`，全局单一来源，PRD NFR-06/Q-08）；`embed-resource` 嵌入 `.rc`（图标、版本信息、`app.manifest`） | 本轮仅文档，不生成产物 |
| 两条构建配置 | cargo feature：`manifest-installed`（默认，`requireAdministrator`）与 `manifest-portable`（`asInvoker`）；见 §6.6 与 §15.4 | 便携包内需 `portable.flag` |
| 产物 | `rust-uninstaller.exe`（单二进制，含 rusqlite bundled） | 无 DLL 依赖（除系统 DLL） |
| 安装包 | Inno Setup（`installer/installer.iss`）：安装到 `Program Files`、开始菜单/桌面快捷方式、可选资源管理器右键「Install & Trace」Shell 扩展注册、可选追踪服务安装、生成 `RemoveService.cmd`、写入卸载信息键 | 卸载时清理自建计划任务与 `PendingDeleteCleanup` 任务 |
| 便携包 | zip：`rust-uninstaller.exe` + `portable.flag` + `README.txt`；不注册任何系统项 | AC-12-1 验证前后注册表/服务差异为空 |
| 代码签名 | **Q-06/D8 裁决**：M1~M5 使用未签名内部构建，构建产物以 `resources/app.manifest` 校验 + `sha256` 校验值归档（每个 CI job 产出 exe 与 sha256）替代签名校验；GA 前再启用 EV 代码签名（`signtool verify /pa /v` 作为该阶段阻断项），驱动为独立签名流水线与独立发布通道（P3） | R-10、Q-06 |
| CI 检查 | 门禁命令、覆盖率口径与降级约定**以 §15.3 为唯一来源**（`cargo fmt --check`、`cargo clippy -D warnings`、`cargo test`、`cargo deny check`、`cargo audit`、按 crate 分别执行的 `cargo llvm-cov` 覆盖率、SBOM 生成 `cargo cyclonedx`）；本表不再重复命令原文，避免两处漂移 | NFR-08、`docs/QA-PLAN.md` §3.2 |
| 版本发布 | 版本号点：`VERSION`、README 徽章与页脚、`CHANGELOG.md`、应用内页脚、日志头部 | NFR-06、ROADMAP M6 退出条件 |

---

## 13. 与 PRD 的需求追踪对照表（模块 → 需求）

| 模块 / 机制 | FR-01 | FR-02 | FR-03 | FR-04 | FR-05 | FR-06 | FR-07 | FR-08 | FR-09 | FR-10 | FR-11 | FR-12 | FR-13 | FR-14 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `registry` / `appx`（§6.1） | ● | | | | ● | ● | | | | | ● | | | |
| `search`（§9.1 归一化与去重） | ● | ● | | | | | | | | | | | | |
| `icons`（§6.1） | ● | | ● | | | | | | | | | | | |
| `process` / `JobSupervisor`（§5.4、§6.2） | | | | ● | ● | ● | ● | | | | | | | |
| `policy`（§8） | | | | | ● | ● | ● | | | | | | | |
| `ResidueEngine`（§9.2） | | | | ● | ● | ● | ● | | | | | | | |
| `plan`（复核树 / 批量合并） | | | | ● | ● | ● | ● | ● | | | | | | |
| `service` / `shell`（§6.3） | | | | | ● | ● | | | | | ● | | | |
| `export`（§3 模块清单 `export` 行、§4.2 `src/export/*`、格式见 `docs/DATA-MODEL.md` §4） | | | | | | | | ● | | | | | | |
| `i18n` / `config`（§9.6） | | ● | | | | | | ● | ● | | | ● | | |
| `etw` / `TraceService`（§9.4） | ● | | | ● | ● | | | | | ● | | | | ● |
| `scheduler` / `startup`（§9.5） | | | | | | | ● | ● | | | ● | | | |
| `ops` / `ProtectedOps`（§8.3、§9.3） | | | | ● | ● | ● | ● | | | | | | ● | |
| `capabilities` / `elevation`（§6.6） | ● | | | | | | | | | | | ● | ● | |
| `cli` / `single_instance`（§6、§12） | | | | | | | | | | ● | | | | ● |
| `ui/*`、`theme`（见 `docs/UI-UX-SPEC.md`） | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |

**NFR 对照**

| NFR | 架构保障 | 位置 |
| --- | --- | --- |
| NFR-01 性能 | 两阶段扫描、虚拟滚动、后台池、节流 ≤10Hz、图标懒加载、目录遍历上限、LRU 图标缓存 | §9.1、§5.1、§5.2 |
| NFR-02 兼容性 | 能力探测、平台抽象 trait、Win7 降级表、矩阵化验收 | §7.1、§6、§9.4、§9.5 |
| NFR-03 权限 | 最小权限模型、安装版静态 `requireAdministrator`、便携版 `asInvoker` 零例外（管理员动作禁用并提示改用安装版）、asInvoker 形态只读降级、不实现运行期降权 | §6.6、ADR-006 |
| NFR-04 安全 | 安全策略网关、白名单、默认 safe、二次确认、`.reg` 备份、输入与 URL 校验、HTML 转义 | §8、ADR-008 |
| NFR-05 可用性 | 快捷键表、焦点与键盘可达、语义化 id（见 UI 规范）、进度与取消 | §5.3、UI 规范 |
| NFR-06 可维护性 | crate 分层、纯逻辑 core、i18n 100% 走键、版本单一来源、规则可单测 | §3、§4、§12 |
| NFR-07 可靠性 | 崩溃隔离与 panic hook、SQLite 事务、幂等删除、队列回执、日志轮转 | §9.3、§9.7 |
| NFR-08 合规 | clean-room、依赖许可证与 SBOM、代码签名隔离、零遥测 | ADR-007、§12 |

---

## 14. 与 PRD 的复核发现（技术可行性审视，不改 PRD）

以下为架构评审发现的技术/一致性事项。**当前状态：F-01~F-09 已由产品经理在 `docs/PRD.md` v0.1.0（修订 1）全部回写**，本文件与 `docs/DATA-MODEL.md` 已按裁定实现，无需再次改动；下表保留原始「问题—依据—建议」以便追溯。

| 编号 | 位置 | 问题 | 依据 | 建议修正 | 处理状态 |
| --- | --- | --- | --- | --- | --- |
| F-01 | PRD §4 FR-01 规则 3 与 AC-01-2 | 去重键写为 `(规范化名称, 发布者, 来源键)`，但「来源键」本身参与去重将使 32/64 位视图与 HKCU/HKLM 的同名同发布者条目**永不合并**，与「合并项保留多来源标签、不重复计数」及 AC-01-2 冲突 | 同一应用常同时出现在 HKLM 与 Wow6432Node 卸载键，来源键不同 | 去重键 = `(规范化名称, 发布者, ProductCode 或规范化安装路径)`，来源键集合 `source_keys[]` 作为属性保留（见 `docs/DATA-MODEL.md` §3.1） | **已回写 PRD（修订 1，规则 3 已改为名称+发布者+锚点）**；`docs/DATA-MODEL.md` §2.3/§3.1 已一致 |
| F-02 | PRD §4 FR-11 规则 3 + AC-11-1 | 「禁用方式必须与 Windows 任务管理器『启动』页一致」在 **Windows 7** 不可验证：任务管理器启动页与 `StartupApproved` 机制均为 Win8+ | Win7 无 `StartupApproved` 键，msconfig 使用 `MSConfig\startupreg` | Win8+ 采用 `StartupApproved`，Win7 使用本工具托管的禁用存储并在界面明示（本设计 §9.5） | **已回写 PRD（修订 1，FR-11 规则 3、AC-11-1/AC-11-5、Q-10）** |
| F-03 | PRD §4 FR-11 规则 1「含 UWP 启动项」 | Windows 无面向第三方的 UWP 启动项全局枚举 API，只能按任务计划 + `SystemAppData`/`StartupApproved` 探测，无法保证完整性 | WinRT `StartupTask` 仅限本包查询 | 将 UWP 启动项表述为「尽力探测并在不完整时提示」，与 R-06 一致 | **已回写 PRD（修订 1，FR-11 规则 1 与异常分支）** |
| F-04 | PRD §4 FR-10 规则 1/6、FR-12 规则 3（`/uninstall_service`、`RemoveService.cmd`） | ETW 方案本身**不需要常驻服务**；PRD 既说「无需内核驱动常驻」又要求追踪服务与卸载服务，AC-10-4 会空跑成功 | 若无可卸载服务，验收无意义 | 明确「追踪服务」职责：**可选用户态服务**，承担（a）以 SYSTEM 托管 ETW 会话供右键 Install & Trace 免 UAC、（b）重启后延迟删除兜底；便携模式不安装（§9.3、§9.4） | **已回写 PRD（修订 1，FR-10 规则 6 改为「可选、非追踪必需」）** |
| F-05 | PRD §4 FR-04 规则 6「Edge 及其附属应用仅提供强制卸载入口」 | 未定义识别规则，存在误判风险（任意含 "Edge" 名称的第三方应用） | 需可测试的判定依据 | 发布者为 `Microsoft Corporation` 且名称匹配 `Microsoft Edge*`（含 WebView2 Runtime），规则 ID `rule.forced-only.microsoft-edge` | **已回写 PRD（修订 1）**；规则 ID 见 `docs/DATA-MODEL.md` §3.5 |
| F-06 | PRD §4 FR-06 规则 3（unpin） | 取消固定依赖未公开 COM 接口 `IStartMenuPinnedList`；任务栏固定项在 Win10+ 无公开 API | 无文档化 API 可用 | unpin 表述为 best-effort（失败记 Warn 不阻断），AC-06-3 明确「尝试执行且在文件删除之前」 | **已回写 PRD（修订 1）**；实现见 §6.3 |
| F-07 | PRD §4 FR-03 规则 2（Ctrl+R 跳转注册表） | `regedit.exe` 的键路径参数属非文档化行为；某些受限环境会失败 | 官方仅文档化 `regedit [/s] [file]` | AC-03-1 允许「跳转失败时自动降级为复制来源键」 | **已回写 PRD（修订 1）**；实现见 §6.2 与 `docs/UI-UX-SPEC.md` §3.1 |
| F-08 | PRD §5 NFR-01「常驻内存 ≤300MB（万级条目、含图标缓存）」 | 图标缓存若不设上限会突破 300MB（10k × 256px RGBA ≈ 2.6GB） | 需明确缓存形态 | 补「图标仅按可视区懒加载，内存缓存 LRU ≤64MB」 | **已回写 PRD（修订 1）**；实现见 §9.1 与 `docs/DATA-MODEL.md` §7 |
| F-09 | PRD §7 追踪矩阵与 §8 Q-03（原写作 `DATA_MODEL.md` / `UI_SPEC.md`） | 下游文档命名与实际交付不一致（同名问题亦出现在 README 文档索引） | 文件名口径 | 统一为 `docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`（并同步 `docs/QA-PLAN.md`） | **已回写 PRD（修订 1，矩阵与 Q-03）**；文档命名以现名为准 |

**工程师技术复核（B/C/D 组）处理状态**：B-1~B-11（crate feature/命名空间、依赖版本 pin、eframe 去默认 wgpu、构建配置表述、`RegSaveKeyExW` 移除、Job Object 创建顺序）、C-2/C-7~C-13（托盘线程约束、延迟删除判断标注为设计判断、WAL 回退、`busy_timeout`、哈希规则、跨卷隔离区、性能口径）、D-1~D-8（§15 全部小节）**已在本文件全部落实**，当前无未关闭项。

**QA 审计（A 组）与两项待确认项处理状态**：`docs/QA-PLAN.md`（commit `796ac70`）列出的 A 组审计项**本文件已全部修正**——A-06（`app-version-footer` 与详情字段 `app-version` 的 id 区分，见 `docs/UI-UX-SPEC.md` §10）、A-07（FR-02/FR-13 的落点：`docs/DATA-MODEL.md` §9 与 `docs/UI-UX-SPEC.md` §13）、A-08（二次确认分级引用改为 `docs/UI-UX-SPEC.md` §5.2，见 §8.1）、A-09（Win7 启动项托管改为引用 PRD FR-11 规则 3 与 AC-11-1 裁定，见 §9.5）、A-10（§12 CI 行改为以 §15.3 为唯一来源）、A-11（§13 `export` 行备注改为模块与文件树依据）、A-13（CSV 示例标题与示例模块一致）、A-14（JSONL/示例中的省略占位补全为合法 UUID v4 与完整 16 hex）、A-18（i18n 缺失键回退 Debug / 非法枚举值回退 Warn，见 §15.6 规则 4 与 UI 规范 §8.1）。两项「待 `docs/QA-PLAN.md` 确认」项**已裁定并结案**：① `egui_kittest` 纳入为 `uninstaller-app` dev-dependency、M1~M2 非阻断（QA §3.6，见本文件 §6、§15.1）；② 覆盖率改为分 crate 判定、仅 `uninstaller-core` 80% 阻断（QA §3.7，见本文件 §15.3）。**§14 当前无未关闭项。**

**未决假设（无 PRD 冲突，纯实现假设，可由工程师在 M1 复核）**

| 编号 | 假设 | 影响 |
| --- | --- | --- |
| A-01 | 图标缓存以 32px（列表）/ 48px（详情）两档 RGBA 存储，磁盘 PNG 持久化，内存 LRU 上限 64MB | NFR-01、R-07 |
| A-02 | 大小估算目录遍历上限：深度 8、条目 50_000、单次预算 2s，超限标记 `size_is_estimated=true` 或「不可用」 | NFR-01、AC-01-4 |
| A-03 | ETW 提供者 GUID 与关键字位在 M4 通过 `wevtutil gp` / `logman query providers` 现场核对后固化（本文不预设 GUID） | FR-10 常量表 |
| A-04 | 便携版与安装版为**两条构建配置**（cargo feature `manifest-installed` / `manifest-portable`，嵌入不同 manifest；`profile` 与此无关），不是运行时切换 | FR-12、FR-13 |
| A-05 | `rust-uninstaller.exe /internal:pending-cleanup`（计划任务兜底入口，便携模式拒绝执行）为内部参数，不列入 PRD FR-14 的公开 CLI；原 `/internal:apply-op` 按 **D6 废除**，不提供该参数 | FR-14 边界、FR-12、D6 |


---

## 15. M1 启动基线

> 本章是 **M1 首日可直接照抄落地**的最小集：依赖、工具链、工作区模板、构建配置、能力探测清单、错误码与 i18n 键规则、文件树核对。**本章未经 `cargo build` 实测的部分以「待验证 + 验证方法」表述**（验证方法：`cargo check` 的缺失 feature 提示 / `cargo tree` / 目标机冒烟），M1 首日由工程师落地后把实际结果回写本章。

### 15.1 最终依赖清单（M1 落地的 `Cargo.toml` 依据）

**M1 首批落码的依赖落地记录（工程师执行，架构师复核，2026-12-31）**：`egui_kittest` 的 feature 实际记为 **`["eframe"]`**（`egui_kittest 0.38.1` 无 `accesskit` feature，见下表末行）；工作区依赖按**精确小版本**写入（`eframe 0.38.1`、`windows 0.101.0`、`winreg 0.56.0`、`rusqlite 0.44.0`、`muda 0.22.3`、`sha2 0.10.9`），语义与下表大版本范围兼容并由 `Cargo.lock` 锁定；`Cargo.toml` 用 `edition = "2021"` + `resolver = "2"`；`deny.toml` 许可证白名单补 **`OFL-1.1`** 与 **`Ubuntu-font-1.0`**（`epaint_default_fonts` 内嵌字体）。差异记录见 `docs/STATE.md` §3 第 4 条。**T09/T10 落码增补（2026-12-31，架构师回写）**：根 `Cargo.toml` 的 `windows` feature 增列 `Win32_System_LibraryLoader`（`GetProcAddress` 导出探测）与 `Win32_UI_HiDpi`（DPI 感知探测）；`crates/uninstaller-platform/Cargo.toml` 新增 `tracing = { workspace = true }`（降级日志）、`rusqlite = { workspace = true, optional = true }` + feature `sqlite = ["dep:rusqlite"]`（默认关闭；本机缺 `cl.exe`/Windows SDK 头文件致 `C1034: stdio.h: 不包括路径集` 时保证 `--target x86_64-pc-windows-msvc` 类型检查干净，B-04 `apps_cache` SQLite 端代码就位、运行待测）与 `[dev-dependencies] uninstaller-core`（`features = ["test-support"]`，供 L2 契约测试复用 core 共享断言）；`crates/uninstaller-app/Cargo.toml` 以 `muda = { workspace = true }` 精确引用根 `Cargo.toml` 已锁定的 `muda = "0.22.3"`（防版本漂移）。`cargo check -p uninstaller-platform --target x86_64-pc-windows-msvc` 与 `--tests` 均退出 0；L2 契约测试 platform 端与 `apps_cache` SQLite 端**代码就位、未运行**。

**工作区公共依赖（`[workspace.dependencies]`）**

| crate | 版本 | features | 用于 | 备注 |
| --- | --- | --- | --- | --- |
| `eframe` | `0.38`（实核 0.38.1） | `default-features = false`，`["glow", "accesskit", "default_fonts", "links", "system_fonts"]` | app | **不得启用默认 `wgpu`**（Win7 无 DX12/Vulkan 后端，见 ADR-001 修订）；`glow` 需 OpenGL ≥2.0 |
| `egui` | `0.38` | 默认 | app（传递） | 表单元件与绘制 |
| `egui_extras` | `0.38` | 默认 | app | 表格/虚拟滚动辅助 |
| `windows` | `0.101`（pin 并提交 `Cargo.lock`） | 见下方 feature 全集 | platform | MSRV 1.85 |
| `windows-core` | `0.101` | 默认 | platform | 手写 `IStartMenuPinnedList` COM 接口与 `#[implement]` |
| `windows-future` | `0.101` | 默认 | platform | `RemovePackageAsync` 的 `IAsyncOperation` 等待 |
| `winreg` | `0.56` | 默认 | platform | 注册表读写封装 |
| `rusqlite` | `0.44` | `["bundled"]` | **仅 app**（`DbActor` 独占连接）；platform 可选依赖 + feature `sqlite = ["dep:rusqlite"]`（默认关闭，`apps_cache` SQLite 端 B-04 代码就位、运行待测）；core 经 `DbSink` 抽象发请求，**不依赖 `rusqlite`**（B-10/E-12） | 内置 SQLite，无系统依赖；本机缺 `cl.exe`/Windows SDK 头文件时须关闭 `sqlite` feature |
| `serde` | `1` | `["derive"]` | 全部 | 配置/数据模型 |
| `serde_json` | `1` | 默认 | 全部 | JSONL 追踪、配置、导出中间结构 |
| `thiserror` | `2` | 默认 | core | 错误层级 |
| `tracing` | `0.1` | 默认 | 全部（T09 起 platform 显式声明） | 日志门面，降级告警经 `tracing::warn!` 输出 |
| `tracing-subscriber` | `0.3` | 默认 | app | 过滤与格式化 |
| `tracing-appender` | `0.2` | 默认 | app | 轮转落盘 |
| `regex` | `1` | 默认 | core | 启发式规则、命令行脱敏 |
| `time` | `0.3` | 默认 | core | UTC 时间与本地化格式 |
| `image` | `0.25` | `["png", "ico"]` | platform | 图标解码与 PNG 缓存 |
| `tray-icon` | `0.29` | 默认 | app | 托盘（约束见 §6.8） |
| `muda` | `0.22.3`（精确 pin，提交 `Cargo.lock`，与 `tray-icon 0.29` 传递版本一致） | 默认 | app（`muda = { workspace = true }`） | 托盘菜单模型；防版本漂移 |
| `sha2` | `0.10` | 默认 | core | `AppId` / `icon_cache_key` / 备份名（§15.4） |
| `crossbeam-channel` | `0.5` | 默认 | app | 事件流 |
| `parking_lot` | `0.12` | 默认 | 全部 | 轻量锁 |
| `embed-resource` | `3` | 默认（`[build-dependencies]`） | app | 嵌入 `.rc` 与 manifest |
| `egui_kittest` | `0.38` | `["accesskit"]`（**dev-dependency**） | app tests | **已由 `docs/QA-PLAN.md` §3.6 确认**：纳入为 `uninstaller-app` 的 dev-dependency（`features = ["accesskit"]`）（M1 落地实测：`egui_kittest 0.38.1` 无 `accesskit` feature，实际记为 `features = ["eframe"]`，2026-12-31 复核确认）；M1~M2 在 CI 中**非阻断**，M3 里程碑评审后决定是否升级为阻断；**仅测试用途，不得进入发布产物**（不引入 `wgpu`）；只做语义 id 可达性、交互后状态变化、快捷键作用域焦点判定三类查询型断言，**不做像素级 diff 阻断** |

**`windows 0.101` feature 全集**（按能力分组，M1 落地时 `cargo check` 校验）

```toml
windows = { version = "0.101", features = [
  # 注册表与文件系统
  "Win32_System_Registry", "Win32_System_LibraryLoader", "Win32_Storage_FileSystem",
  # 进程、线程、句柄、Job、Restart Manager
  "Win32_System_Threading", "Win32_System_ProcessStatus",
  "Win32_System_JobObjects", "Win32_System_RestartManager",
  "Win32_System_Diagnostics_ToolHelp",
  # 服务与安装器
  "Win32_System_Services", "Win32_System_ApplicationInstallationAndServicing",
  "Win32_Devices_DeviceAndDriverInstallation",
  # Shell / 窗口 / GDI / 控件
  "Win32_UI_Shell", "Win32_UI_Controls", "Win32_UI_WindowsAndMessaging", "Win32_UI_HiDpi",
  "Win32_Graphics_Gdi",
  # COM / 变体 / Ole / 安全
  "Win32_System_Com", "Win32_System_Variant", "Win32_System_Ole",
  "Win32_Security",
  # 任务计划
  "Win32_System_TaskScheduler",
  # ETW 与 Tdh（Tdh* 与 StartTraceW 同在本 feature）
  "Win32_System_Diagnostics_Etw",
  # WinRT 激活与 MTA
  "Win32_System_WinRT",
  # WinRT 命名空间（PackageManager / Package / IIterable）
  "Management_Deployment", "ApplicationModel", "Foundation_Collections",
]}
```

> **最终 feature 以 `cargo check` 的缺失提示为准**：`windows` 的 feature 名称随版本可能微调，落地时若报「feature 不存在」或「方法/类型不在作用域」，按提示增删并**回写本节**（同时更新 §6 各表的 feature 列）。任何 `unsafe` 调用块必须标注对应的文档化 API 名称。**ADR-010 十二项运行时探测清单（T09 代码就位、运行实测待补，实测值须在带 Windows SDK 环境产生，不得记为通过）**：`PlatformCapabilities` 十二字段逐项置位——① `registry_uninstall`（`HKLM\...\Uninstall` `KEY_READ | KEY_WOW64_64KEY` 可读）、② `msi`（`MsiEnumProductsW` 首次返回 `ERROR_SUCCESS`/`ERROR_NO_MORE_ITEMS`）、③ `store_apps`（`PackageManager::new()` 激活）、④ `startup_approved`（`HKCU\...\StartupApproved\Run` 存在）、⑤ `etw_modern`（`StartTraceW` + `ControlTraceW(STOP)`）、⑥ `nt_kernel_logger`（ETW 探测同批派生，Win7 退化路径）、⑦ `task_scheduler`（`CoCreateInstance` + `ITaskService::Connect`）、⑧ `restart_manager`（`RmStartSession` + `RmEndSession`）、⑨ `nested_job`（`CreateJobObjectW` + `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`）、⑩ `per_monitor_dpi`（`GetModuleHandleW("user32.dll")` + `GetProcAddress("GetDpiForWindow")`，即 `Win32_System_LibraryLoader` 与 `Win32_UI_HiDpi` 用途）、⑪ `elevated`（`OpenProcessToken` + `TokenElevation`）、⑫ `read_only`（由 `elevated` 派生，asInvoker 只读降级）；实现见 `crates/uninstaller-platform/src/capabilities/{mod.rs,probe.rs}`，探测结果缓存供日志头部排障，**不以版本号字符串比较代替**（ADR-010）。

### 15.2 `rust-toolchain.toml`

```toml
[toolchain]
channel = "1.99"
components = ["rustfmt", "clippy", "rust-src"]
targets = ["x86_64-pc-windows-msvc", "i686-pc-windows-msvc"]
profile = "minimal"
```

- **MSRV 依据（D2 已裁决）**：`eframe 0.38.1` 要求 Rust 1.95、`windows 0.101` 要求 1.85，二者取高者为 1.95；用户裁决 **D2** 将本仓库 MSRV 上修至 **1.99**（本机实测 `rustc 1.99.0`，与 `cargo 1.99.0`），故 `channel = "1.99"` 且 `Cargo.toml` 写 `rust-version = "1.99"`。三处口径必须一致：本节、`.github/CONTRIBUTING.md` 前置条件、`docs/IMPLEMENTATION-SPEC.md` §6。
- `rust-src` 用于 `cargo expand`/调试与内联源码阅读（非必需但有助于 Win32 绑定排障）。
- 工具链固定后，CI 用 `rustup show`（或 `rust-toolchain.toml` 自动生效）保证一致性；不在 CI 中 `rustup update`。**T09 复跑记录（2026-12-31）**：工具链文件未改动；该工具链下 `cargo check -p uninstaller-platform --target x86_64-pc-windows-msvc` 与 `--tests` 均退出 0，feature 增列与依赖调整已按 §15.1 回写；`cargo test -p uninstaller-platform` 仍受 GNU 侧 `dlltool` 无配套 `as.exe`（无法生成 import library）与 MSVC 侧 `cl.exe` 不在 PATH、缺 UCRT/Windows SDK 头文件（`C1034: stdio.h: 不包括路径集`）阻断，能力探测运行实测待带 SDK 环境补录。

### 15.3 `Cargo.toml` 工作区最小模板与 CI 门禁约定

```toml
[workspace]
members = ["crates/uninstaller-core", "crates/uninstaller-platform", "crates/uninstaller-app"]
# 条件性成员，默认不参与默认构建（P3）：
exclude = ["crates/uninstaller-driver"]
resolver = "2"             # 与 edition 2021 匹配；若 M1 升级到 edition 2024 再改 "3"

[workspace.package]
version = "0.1.0"          # 与根 VERSION 文件一致，构建脚本校验不一致即 fail
edition = "2021"
rust-version = "1.99"
license = "Apache-2.0"             # D4 已裁决：立即以 Apache-2.0 发布，LICENSE 由工程师落盘（根目录 LICENSE 文件）
authors = ["rust-uninstaller contributors"]

[workspace.lints.rust]
unsafe_op_in_unsafe_fn = "deny"
missing_docs = "warn"

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
undocumented_unsafe_blocks = "deny"
unwrap_used = "deny"

[profile.release]
opt-level = "s"
lto = "thin"
codegen-units = 1
strip = "symbols"
# 不设置 panic = "abort"：见下方说明
```

- **`panic` 取舍（已定，待 M1 复核）**：`panic = "abort"` 与 `docs/ARCHITECTURE.md` §9.7 的「panic 隔离（`catch_unwind`）」冲突——采用 `abort` 时 panic hook 仍能写崩溃日志，但无法在同进程内恢复为错误态视图。**当前基线：保持默认 `panic = "unwind"`**。若 M1 实测体积/性能收益显著，可改为 `abort` 并同步修订 §9.7（把「UI 线程 fuse」改为「崩溃即退出并写日志」）。
- **CRT 静态链接（二选一，已定）**：采用 `.cargo/config.toml`（写死，不用 `RUSTFLAGS` 环境变量）：

```toml
# .cargo/config.toml
[target.'cfg(all(windows, target_env = "msvc"))']
rustflags = ["-C", "target-feature=+crt-static"]
```

  理由：环境变量方式在不同 CI runner 上易丢失；`config.toml` 随仓库走。副作用：`crt-static` 下 `cdylib`（若未来做 Shell 扩展 DLL）需额外配置，M1 不做 DLL，无影响。
- **`version` 单一来源**：根 `VERSION` 文件为源，`build.rs` 在构建期读取并与 `[workspace.package].version` 比对，不一致时 `panic!` 终止构建（防版本漂移，NFR-06）。
- **CI 门禁命令**（Windows runner；与 `docs/QA-PLAN.md` §3.2 GATE-01~GATE-08 逐条对齐：GATE-01/02/03/04/06/07/08 失败即阻断，**GATE-05 为趋势记录、不阻断**。GATE 编号仅指 §3.2 的可执行门禁；文档中曾出现的 `GATE-09` 悬空引用已在 T04 清除，质量目标 QG-01~QG-08 的对应门禁/章节以 `docs/QA-PLAN.md` §1.1 为准）：

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check            # 许可证 + 公告（deny.toml）
cargo audit                 # 已知漏洞
cargo cyclonedx             # SBOM 归档（GATE-08；含 Cargo.lock 与 exe 校验值归档）

# 覆盖率：分 crate 判定，不再对 workspace 施加单一 80% 阈值
cargo llvm-cov -p uninstaller-core     --fail-under-lines 80   # GATE-04 阻断：核心 ≥80%
cargo llvm-cov -p uninstaller-platform --fail-under-lines 60   # GATE-05 趋势：平台 ≥60%，只统计不阻断
cargo llvm-cov -p uninstaller-app      --fail-under-lines 40   # GATE-05 趋势：应用 ≥40%，只统计不阻断
```

  > **工具链缺失时的降级（D3 裁决，不得静默跳过）**：`cargo llvm-cov` / `cargo deny` / `cargo audit` / `cargo cyclonedx` 在构建机上缺失时，先「尝试安装（`cargo install <tool>`）；安装失败则按 `docs/QA-PLAN.md` §3.2 的书面降级路径」处理，当轮 PR 必须写明缺失工具、已执行的替代检查与降级结论，并回写 `docs/QA-PLAN.md` §3.2 与本节的工具可用性记录。**架构师实测（2026-12-30）**：`rustc/cargo 1.99.0`；已装目标含 `x86_64-pc-windows-msvc`/`x86_64-pc-windows-gnu`，**缺 `i686-pc-windows-msvc`**；`cargo llvm-cov`/`deny`/`audit`/`cyclonedx` **均未安装**；`crates.io` 可达；本机 MSVC 工具集两套——VS 2022 BuildTools `14.44.35207`（`C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\`）与 VS 18 Community `14.52.37025`（`E:\Program Files\Microsoft Visual Studio\18\Community\VC\Tools\MSVC\`），均含 `link.exe`；但**缺 Windows SDK**：`Windows Kits` 下无 `10`，`8.1` 仅有 `References`（无 `Lib`/`bin`），故 `kernel32.lib`、`rc.exe`/`mt.exe` 均不存在，PATH 上亦无 `dlltool.exe`，`x86_64-pc-windows-msvc` 链接会失败。工程师首次落地须先 `rustup target add i686-pc-windows-msvc` 并安装 Windows SDK；未补齐前 GATE-01/02/03 仅能跑 `uninstaller-core`（不依赖链接，见本节第 8 条），已记入 `docs/STATE.md` 已知坑。 **工程师实测（2026-12-31）**：`i686-pc-windows-msvc` 目标已随 T01 安装（仅 std，无 32 位 host 链接器）；`cargo install --locked cargo-llvm-cov cargo-deny cargo-audit` 失败（`error calling dlltool 'dlltool.exe': program not found` → `could not compile windows-sys (lib)`，退出码 101），改由 GitHub Release 预编译二进制装入 `~/.cargo/bin`：cargo-llvm-cov 0.9.4 / cargo-deny 0.22.3 / cargo-audit 0.23.0 / cargo-cyclonedx 0.5.10 四条 `--version` 均返回版本号；`cargo deny --offline check`（advisory 缓存 `2aa72f0`，2026-12-14）退出 0、`cargo audit --no-fetch` 退出 0（4 条 unmaintained、无漏洞）；`cargo llvm-cov -p uninstaller-core` 报 `error[E0463]: can't find crate for profiler_builtins`（`x86_64-pc-windows-gnu` 的 std 不带 profiler_builtins、`x86_64-pc-windows-msvc` 缺 SDK 不可链接），覆盖率按本节第 5 条降级顺序 ③ 处理；B1~B4 仍因缺 Windows SDK（`kernel32.lib`/`rc.exe`）无法链接。 **架构师复核（2026-12-31，默认环境 `1.99-x86_64-pc-windows-gnu`）**：`cargo check --workspace` 退出 0（`build.rs` 仅打印资源编译跳过 warning）；失败集中在需要 `dlltool`/`link` 的环节——`cargo test --workspace` 在编译 `windows-result`/`windows-strings`/`windows-core` 时报 `error calling dlltool 'dlltool.exe': program not found`（退出 101），`cargo build -p uninstaller-app` 同样退出 101。**覆盖率判据受阻未验证，不得记为通过**（`docs/QA-PLAN.md` §3.2 降级顺序 ③，与 `docs/STATE.md` §3、`docs/IMPLEMENTATION-SPEC.md` §6.5、`docs/TASKS.md` T08 行同口径）。

  **覆盖率口径**（已由 `docs/QA-PLAN.md` §3.7 确认；其 §3.2 的 GATE-04/05 为执行口径来源）：

  1. **阻断范围**：仅 `uninstaller-core` 的行覆盖率 ≥80% 阻断（GATE-04）；`uninstaller-platform`（≥60%）与 `uninstaller-app`（≥40%）只出趋势报告、**M1~M5 不阻断**（GATE-05），M6 由主理人按趋势决定是否将 `uninstaller-platform` 升级为阻断。因此 GATE-05 的两条 `cargo llvm-cov` 命令在 CI 中以 `continue-on-error: true` 执行并归档 lcov 报告，**不参与本次构建的成败判定**；GATE-04 则失败即阻断。**不对 workspace 施加统一 80%**（会把 platform/app 的 Win32 薄封装与立即模式绘制代码一并拉入阻断，实际无法达成或被迫写无意义测试）。
  2. **分母口径**：报告固定为「lines covered / lines coverable」；**不统计** `build.rs`、`main.rs` 入口、`#[cfg(test)]` 模块、生成代码与 `resources/*.rc`。
  3. **不得豁免的规则用例**：即使所在 crate 覆盖率超线，以下规则用例缺失仍判门禁不通过——`docs/DATA-MODEL.md` §3.1、§3.2、§3.3、§3.4、§4.4、§6.1 与本文件 §15.4、§15.6。
  4. **排除行审计**：`#[ignore]` 与 `#[cfg(not(windows))]` 排除的代码在报告中单列「排除行数」；排除行数超过该 crate 总行数 **15%** 时，须架构师**书面确认**（PR 说明或评审记录），否则不得合并。
  5. **不可用时的降级顺序**（`cargo llvm-cov` 依赖 `llvm-tools-preview` 组件）：① `cargo llvm-cov` 去掉 `--fail-under-lines`，由 CI 脚本解析 `--json`/`lcov` 输出自行判定阈值；② `cargo tarpaulin`（仅覆盖 `uninstaller-core`）；③ 退化为「覆盖率不进阻断门禁，M1~M6 每次里程碑评审人工核对趋势报告」。**任何降级必须在当轮 PR 说明并回写本节与 `docs/QA-PLAN.md` §3.2，不得静默跳过。**
  6. **UI 测试（`egui_kittest`）的门禁地位**：`uninstaller-app` 的 kittest 用例随 `cargo test --workspace` 执行，但 **M1~M2 在 CI 中非阻断**（其图像快照路径的抖动与代码质量无关，阻断会造成假红灯）；M3 里程碑评审按 `docs/QA-PLAN.md` §3.6 的四项条件决定是否升级为阻断。用例只允许三类查询型断言（语义 id 可达性、交互后状态变化、快捷键作用域焦点判定），**不做像素级 diff 阻断**；该依赖为 dev-dependency，**不得进入发布产物**。
  7. 以上降级与阈值调整**均已由 `docs/QA-PLAN.md` §3.6/§3.7 裁定**，本节不再保留「待 M1 确认后回写」的未决项；后续若调整阈值，先改 `docs/PRD.md` 的 NFR，再同步本节与 `docs/QA-PLAN.md` §3。
  8. **core 测试的跨平台性**：`cargo test -p uninstaller-core` 使用 `FakePlatformProvider` 与注入的 `Clock`，可在**任意平台（含 Linux runner）** 执行，即 §15.3 的 GATE-03/04 对 `uninstaller-core` 不依赖 Windows runner；`uninstaller-platform` / `uninstaller-app` 的测试与门禁必须在 Windows runner（`docs/QA-PLAN.md` §2.1 分层策略）。

### 15.4 两条构建配置、`build.rs` 契约与哈希规则

**feature 与产物命名**

| feature | manifest | 产物 | 分发形态 |
| --- | --- | --- | --- |
| `manifest-installed`（**默认**） | `resources/app.manifest`（`requireAdministrator`） | `rust-uninstaller.exe` | Inno Setup 安装包 |
| `manifest-portable` | `resources/app.portable.manifest`（`asInvoker`） | `rust-uninstaller-portable.exe` | 便携 zip（内含 `portable.flag`） |

- 两个 feature 互斥：**同时开启**时 `build.rs` 报错终止；**都未开启**时按默认 `manifest-installed` 处理（不报错）。
- 构建命令：

```text
# 安装模式（默认 feature）
cargo build --release -p uninstaller-app
# 便携模式
cargo build --release -p uninstaller-app --no-default-features --features manifest-portable
```
- **CI 矩阵**：`{i686, x86_64} × {installed, portable}` 共 4 个 job；每 job 产出 exe + sha256 校验值，并归档 `Cargo.lock` 与 SBOM（`cargo cyclonedx`）。

**`build.rs` 契约（app）**

1. 读仓库根 `VERSION`（如 `0.1.0`）→ 与 `CARGO_PKG_VERSION` 比对，不一致即 `panic!`。
2. 生成 build 号：`yymmddhhmm`（两位年+月+日+时+分），来源优先 `BUILD_ID` 环境变量，缺失时按**构建时 UTC 时间**即时生成并 `cargo:rustc-env=APP_BUILD_ID=<yymmddhhmm>`；同时 `cargo:rustc-env=APP_VERSION=<VERSION>`。**只注入、不回写**：`build.rs` 不得修改 `VERSION`/`CHANGELOG.md`/`README` 等任何仓库文件（D8/Q-08，`VERSION` 为唯一来源）。
3. 写 `resources/app.rc`（运行时生成，不入库）：图标 `assets/app.ico`、`RT_MANIFEST`（`1 24 "<manifest 绝对路径>"`，manifest 必须字节原样嵌入）、版本资源（ProductName/FileVersion/ProductVersion，`ProductVersion` 用 ASCII `V<ver> build <id>` 以免资源编译器转码乱码）。
4. 按 feature 二选一决定 manifest（`manifest-installed` → `app.manifest`；`manifest-portable` → `app.portable.manifest`），嵌入走 `rc.exe`，缺失时回退 `windres`（`RC_WINDRES` 指程序、`RC_PREPROCESSOR` 指预处理器如 `cl.exe /EP`）；两者都不可用时 `cargo:warning` 跳过且不崩溃。
5. `cargo:rerun-if-changed=VERSION`、`cargo:rerun-if-changed=resources/`、`cargo:rerun-if-env-changed=BUILD_ID`。
6. **禁止**在 `build.rs` 中做网络访问；外部程序只允许资源编译器（`embed-resource` 及其 `windres` 回退），不得执行其它命令（NFR-08）。
7. 渲染与资源编译代码放在 `crates/uninstaller-app/build_support.rs`，由 `build.rs` 以 `include!` 展开，保证两侧文件均 ≤200 行（§4.3）。

> **M1 实测注记（2027-01-02）**：本机无 Windows SDK（无 `rc.exe`/`mt.exe`），用 `windres` + `cl.exe /EP` 回退即可完整嵌入图标、`VERSIONINFO` 与 `RT_MANIFEST`，`windres` **不会改写** manifest 字节（已逐字节核对）。曾出现的「SxS 无效 Xml、exe 起不来」真实根因是 manifest 的 XML 注释里含连续两个连字符（XML 规范禁止），已修：**manifest 注释内不得出现 `--`**。校验手段：二进制内检索 `level="requireAdministrator"` / `level="asInvoker"`（UTF-8 原样存放，非 UTF-16），辅以 `objdump -h` 的 `.rsrc` 段。

**哈希与标识生成规则（写死，可单测；与 `docs/DATA-MODEL.md` §2.3/§3.1 一致）**

| 标识 | 输入 | 算法 | 输出格式 |
| --- | --- | --- | --- |
| `AppId` | `canonical_string`（见下） | `sha256(canonical_string)`；取**前 16 字节**；`byte[6] = (byte[6] & 0x0F) 或 0x40`（置版本 4）；`byte[8] = (byte[8] & 0x3F) 或 0x80`（置 RFC 4122 变体位 10） | RFC 4122 小写连字符格式 `xxxxxxxx-xxxx-4xxx-8xxx-xxxxxxxxxxxx`（8-4-4-4-12） |
| `icon_cache_key` | 图标源标识（"来源类型 + 规范化源路径 + 图标索引 + 尺寸档"） | `sha256(...)` | `sha256:<hex 前 16 位>:<size>`，如 `sha256:3f9a1c2b7d4e5f60:32`；文件名 `<hex 前 16 位>_<size>.png` |
| 备份文件名 | 注册表键全路径 + 会话内序号 | `sha256(键路径)` | `<seq>-<sha256 前 8 位>.reg`，如 `12-9ab3c4d5.reg` |
| 图标内存缓存键 | 同 `icon_cache_key` | — | LRU 容量 ≤64MB（按实际字节数累计） |

**`canonical_string` 拼接规则（`AppId` 单测基准）**

```text
canonical = norm(display_name) + "\u{1F}" + norm(publisher) + "\u{1F}" + anchor
norm(s)   = 去零宽字符(U+200B..U+200D, U+FEFF) → 全角转半角 → 去控制字符（含 U+001F）→ 折叠连续空白为单个 U+0020 → trim → to_lowercase()   # 完整 NFKC 本轮不做，裁定见本节 :1543
publisher 缺失 → 空串（不写 "unknown"）
anchor    = "pc:" + upper(ProductCode)            若存在 ProductCode / Appx PackageFamilyName
          | "loc:" + normalize_path_for_compare(InstallLocation)  若存在安装路径
          | "none"                               两者皆缺
```

- 分隔符固定为 `U+001F`（单元分隔符），**不得**出现在 `norm()` 结果中（`norm()` 已剥离控制字符；若输入含 `U+001F` 则在 `norm()` 中删除）。
- 空字段处理写死为**空串占位**（不省略字段），保证「字段数量变化」不会与别的记录产生相同拼接串。
- 单测用例至少覆盖：中文名 + 空发布者、`Example Studio 2026` 与 `example  studio 2026`（折叠空白后相同）、带 ProductCode 与无 ProductCode 的同名条目（得到不同 `AppId`）、含零宽字符名称。 **`norm()` 落地边界（架构师裁定，2026-12-31，不新增依赖）**：本轮**不做完整 NFKC**，实现固定为「去零宽字符 → 全角转半角 → 去控制字符（含 `U+001F`）→ 折叠连续空白 → trim → 小写」（顺序与上式等价，见 `crates/uninstaller-core/src/search/normalize.rs` 文件头注释）；连字（ﬁ）、带圈数字（①）、半角片假名等需 NFKC 兼容分解的字符**不覆盖**，依据是 §15.1 依赖表未列 `unicode-normalization`（新增依赖须先过 GATE-06 并回写本节）。已覆盖的用例：中文名 + 空发布者、空白折叠等价、ProductCode 有/无、零宽字符（`docs/STATE.md` §3 第 5 条）。

### 15.5 Windows 最低 API 级别 / 能力探测清单（`capabilities.rs` 输入规格）

| 能力 | Win7 SP1 | Win8/8.1 | Win10/11 | 探测方法 | 不可用时行为 |
| --- | --- | --- | --- | --- | --- |
| 注册表卸载键 / `EstimatedSize` | ✓ | ✓ | ✓ | 直接读 | — |
| MSI 产品枚举（`MsiEnumProductsW`） | ✓ | ✓ | ✓ | 首次调用返回 `ERROR_SUCCESS`/`ERROR_NO_MORE_ITEMS` | 降级为仅注册表键 |
| Appx / `PackageManager` | ✗ | ✓ | ✓ | `RoGetActivationFactory("Windows.Management.Deployment.PackageManager")` 成功即视为可用 | Store 分组不渲染；`/store_apps` 提示「当前系统不支持」 |
| `StartupApproved` 启用/禁用 | ✗ | ✓ | ✓ | 键存在性 + 可写探测 | Win7 走 `ToolManaged`（§9.5） |
| ETW `Microsoft-Windows-Kernel-File` / `-Kernel-Registry` | 字段不足 | ✓ | ✓ | `StartTraceW` + `EnableTraceEx2` 试探（或 `logman query providers` 结果缓存） | Win7 退化 `NT Kernel Logger`；被占用即明示不可用 |
| `NT Kernel Logger` 独占会话 | ✓ | ✓ | ✓ | `StartTraceW(KERNEL_LOGGER_NAME)` 返回 `ERROR_ALREADY_EXISTS` 判占用 | 追踪不可用，UI 明示 |
| 任务计划 COM（`ITaskService`） | ✓ | ✓ | ✓ | `CoCreateInstance` + `Connect` | 回退 `schtasks.exe` |
| `PrivateExtractIconsW` | ✓（**路径上限 260**） | ✓ | ✓ | 编译期存在性 | 超长路径改 `ExtractIconExW` 或分组默认图标 |
| `EnumServicesStatusExW(SC_ENUM_PROCESS_INFO)` | ✓ | ✓ | ✓ | 调用返回 `ERROR_SUCCESS` | 退回 `EnumServicesStatusW`（无 PID） |
| Restart Manager（`RmStartSession`） | ✓（Vista+） | ✓ | ✓ | 调用返回 `ERROR_SUCCESS` | 回退 `CreateFileW(share=0)` 探测 |
| 嵌套 Job（`AssignProcessToJobObject` 到父 Job） | ✗ | ✓ | ✓ | 依 `Assign` 的 `ERROR_ACCESS_DENIED` 判定（§5.4 步骤 3） | 降级 `TerminateProcess` + Toolhelp 枚举 |
| `GetDpiForWindow`（per-monitor DPI v2） | ✗ | ✗ | ✓ | 编译期 + 运行期存在性 | 用 `GetDeviceCaps(LOGPIXELSX)` 系统 DPI（100%~200% 下可接受） |
| `SHLoadIndirectString`（解析 `ms-resource:`） | ✓ | ✓ | ✓ | 编译期 | 显示 `PackageId.Name` |
| `RegDeleteTreeW` | ✓（Vista+） | ✓ | ✓ | 编译期 | 自写递归删除（不推荐） |
| OpenGL 渲染上下文（`glow`） | 需 **OpenGL ≥2.0** | ✓ | ✓ | 启动早期读 `glGetString(GL_VERSION)` 解析主版本（落点 `platform::gl::parse_gl_version`/`supports_required`，`app::UiApp::check_gl` 首帧调用；debug 构建可用 `RU_FORCE_GL_VERSION` 伪造版本串复核） | 明确错误界面 + 建议（R-13），非静默失败；界面落点 `app::ui::gl_error`，独占窗口，三项建议 +「保存日志」写 `<data_root>/logs/gl-error.log` |
| 托盘 Shell 通知区域（`tray-icon`） | 待 M4 验证 | ✓ | ✓ | M4 最小样例实机验证 | 无托盘，仅主窗口（R-13） |

> 探测结果缓存于 `PlatformCapabilities`，写入 `log-viewer` 头部与日志（便于排障）；探测**不得**以版本号字符串比较代替（ADR-010）。

> **E-02 落点结论（T15，2027-01-01）**：GL 早检落在 `platform::gl`（纯版本串解析，`#![forbid(unsafe_code)]` 之外但无 unsafe）+ `app::UiApp::check_gl`（首帧 `frame.gl()` 取 `GL_VERSION`）+ `app::ui::gl_error`（独立错误界面）。判定规则：解析失败或主版本 < 2 即视为不可用（不静默放过）；命中后不进入主界面、不白屏、不静默退出，界面给出三项建议（更新显卡驱动 / 改用本机会话 / 使用 CLI 参数）与「保存日志」。Win7 SP1 / RDP 的 ENV-01~04 真机记录仍受 D11（快照 VM 不可用）阻塞，不记为通过。

### 15.6 错误码最小集与 i18n 键命名规则

| 域 | code（稳定字符串） | 触发 | i18n 键 |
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

**i18n 键命名规则**

1. 结构：`<域>.<对象>.<动作或状态>`，全小写下划线分段，如 `error.policy.backup_failed`、`cleanup.reason.inside_install_path`、`log.file_delete.in_use`、`dialog.uninstall_wizard.title`、`btn.delete_selected`。
2. 域前缀固定集合：`error.` / `log.` / `cleanup.reason.` / `dialog.` / `wizard.` / `btn.` / `label.` / `menu.` / `status.` / `hint.` / `banner.` / `tray.`。
3. 带参词条使用占位符 `{0}`、`{1}`（位置参数，与 `message_args` 对应），**不使用**命名占位符（便于三种语言重排）；不得在词条内拼接语法依赖语言的片段。
4. 同一语义在简中/繁中/英文必须**同键**；缺失翻译键回退 `zh-CN` 并记 **Debug**（`zh-CN` 亦缺失才显示键名并记 Warn）；`AppConfig.language` 非法枚举值回退 `zh-CN` 并记 **Warn**（`config.language_invalid`），两条规则与 `docs/UI-UX-SPEC.md` §8.1、PRD AC-09-1 完全一致。
5. 键一旦发布不得重命名（只可新增）；废弃键保留至少一个版本并标注 `deprecated.` 前缀。
6. 词条文件按域拆分为 `catalog_<locale>/<domain>.rs` 或单文件 `catalog_<locale>.rs`（≤200 行/文件，超限按域拆分，见 §4.3）。
7. **M1 落码范围（T14，2027-01-01）**：M1 只落 `zh-CN` 词条表（`crates/uninstaller-app/src/i18n/catalog_zh_cn.rs`）；繁中 `zh-Hant` 与英文 `en` 随 M5 的 T21 补齐，期间两者走回退链显示 `zh-CN` 文案（语义即「未翻译」，不视为缺失）。界面源码不得出现硬编码中文，由 `i18n/tests.rs` 的源码扫描用例守卫。

### 15.7 文件树补齐与三方一致性核对

**补入 §4.2 文件树的条目（按轮次累计）**

| 路径 | 说明 | 依据 |
| --- | --- | --- |
| `crates/uninstaller-platform/src/win/consts.rs` | Win32 常量、CLSID/GUID、消息与错误码常量表（M4 固化 ETW 提供者 GUID 与关键字位） | §6.7 要求「不预设 GUID，M4 现场核对后固化」，原文件树缺该文件 |
| `crates/uninstaller-app/src/ui/ids.rs` | 语义化 kebab-case id 常量表（唯一登记处，与 `docs/UI-UX-SPEC.md` §10 一一对应，兼作 AccessKit 标识） | `docs/UI-UX-SPEC.md` §10 声明「在 `ui` 层的常量表中定义」 |
| `crates/uninstaller-core/src/services/mod.rs`（+ `scan.rs`/`residue.rs`/`orchestrator.rs`/`trace.rs`/`startup.rs`） | L2 服务类载体：`ScanService`、`ResidueEngine`、`UninstallOrchestrator`、`TraceService`、`StartupService` | §7.2 类图与 §9.1/§9.2/§9.4/§9.5 已定义契约但 §3/§4.2 无载体文件（原缺口 1） |
| `crates/uninstaller-core/src/db/mod.rs` | `DbRequest` / `DbReply` 类型与 `DbSink` trait（core 侧存储抽象；**core 不依赖 `rusqlite`**，请求类型不携带 rusqlite 类型，B-10/E-12） | §7.2 中 `ConfigService`、`ScanService` 只依赖 core 侧 `DbSink`，实现 `DbActor` 在 app；Cargo 依赖方向 `platform → core`、`app → core`、`app → platform`（core 不依赖 app/platform） |
| `crates/uninstaller-app/src/state/db_actor.rs` | `DbActor`：独占 `rusqlite::Connection` 的数据库线程 | §5.1 线程拓扑、§9.6 SQLite 与 §15.1 的 `rusqlite` 归属（app）要求有载体文件（原缺口 2） |

**三方核对结论（文件树 ↔ 模块清单 ↔ UI 语义 id）**

| 核对项 | 结论 |
| --- | --- |
| §3 模块清单的 28 个模块（`driver` 为 P3 条件项，另计） | 均在 §4.2 文件树有对应目录/文件（`types`/`search`/`policy`/`plan`/`session`/`export`/`i18n`/`config`/`logging`/`errors`/`provider`/`services`/`db`/`registry`/`appx`/`icons`/`process`/`exec`/`service`/`shell`/`scheduler`/`etw`/`ops`/`capabilities`/`ui`/`cli`+`single_instance`+`tray`+`state`） |
| §7.2 的五个 L2 服务与 `DbActor` | 载体文件已补齐：`core/src/services/{scan,residue,orchestrator,trace,startup}.rs`、`app/src/state/db_actor.rs`；core 侧经 `core/src/db/mod.rs` 的 `DbSink` trait 发 `DbRequest`，实现为 app 的 `DbActor`（Cargo 依赖方向 `platform → core`、`app → core`、`app → platform`，core 不依赖 app，`crossbeam-channel` 仍只归 app，见 §15.1） |
| §4.2 中 core 的 `provider.rs` | 与 §3「`provider`（trait 定义）」一致（core 只定义 trait，platform 实现） |
| UI 语义 id（`docs/UI-UX-SPEC.md` §10，共 33 个） | 均可在 §4.2 的 `ui/*` 与对话框文件中找到宿主（`app-shell`→`ui/shell.rs`；`group-switcher`→`ui/group_switcher.rs`；`wizard-review-tree`→`ui/dialogs/review_tree.rs`；`pending-delete-panel`→`ui/dialogs/pending_delete.rs`；`risk-badge`→`ui/widgets/risk_badge.rs`；`app-version-footer`→`ui/status_bar.rs` 等），并在 `ui/ids.rs` 集中登记 |
| §6 表提到的实现文件 | `win/consts.rs`（已补入）、`ops/quarantine.rs`、`ops/pending_delete.rs`、`ops/audit.rs`、`etw/resolve.rs` 等均在树内 |
| 未在树内但被引用的方案 | `crates/uninstaller-driver/minifilter/`（P3，`exclude` 于默认构建）——已在 §4.1/§15.3 说明，非缺失 |

**服务载体文件的规模约定**：`services/*.rs` 在 M1 落地时按 §4.3 的 200 行硬阈值继续拆分（同一目录内按职责加后缀，如 `services/scan_emit.rs`、`services/residue_merge.rs`），只增文件、不新增模块、不改 crate 边界；`services/mod.rs` 仅做构造与 `pub use` 重导出。`DbRequest` / `DbReply` / `DbSink` 保持单一事实来源（`core/src/db/mod.rs`），`app/src/state/db_actor.rs` 只实现 `DbSink` 的消费端线程（`crossbeam-channel` 归 app，§15.1），不在 app 侧重复定义请求类型。
