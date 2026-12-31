# 数据模型

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/DATA-MODEL.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认，待开发实施（M0 文档基线已交付；M1 首批落码进行中，见 `docs/STATE.md`） |
| 责任人 | 高见远（架构师） |
| 需求来源 | `docs/PRD.md`（FR-01~FR-14、NFR-01~NFR-08） |
| 关联文档 | `docs/ARCHITECTURE.md`（§5 并发、§8 策略、§9 子系统）、`docs/UI-UX-SPEC.md` |
| 语言与命名 | Rust 类型名用 `UpperCamelCase`，字段用 `snake_case`，枚举值用 `snake_case` 字符串并参与序列化（稳定、不随重命名漂移） |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0 | 高见远 | 初版：通用约定、核心类型（`InstalledApp`/`StartupEntry`/`CleanupItem`/`TraceRecord`/`UninstallSession`/`AppConfig`/`BatchJob`/`ExportPayload`）、枚举与风险规则、SQLite DDL 与迁移、导出格式、生命周期、示例数据 |
| 2026-12-30 | v0.1.0 | 高见远 | 依 `docs/QA-PLAN.md` 审计修正：§6.3/§8 示例中的省略占位（`session_id`、`record_id`、`icon_cache_key`）补全为完整合法值并加注说明；§8.11 标题对齐示例模块（`format=csv` / `module=app_list`）；§3.3 的 `UserChoice` 键路径与 §6.1 迁移描述去省略写法；§9 补 FR-02（搜索与排序字段）与 FR-13（权限/只读字段）两行，并修正 §2.11 的架构依据为 `§4.2 src/export/*` |
| 2026-12-30 | v0.1.0 | 高见远 | 新增「目录」（按 §1~§9 与二级章节生成锚点链接）；未改动任何章节编号、字段定义与示例取值 |
| 2026-12-30 | v0.1.0 | 高见远 | 拟真示例修正（QA 审计 AU-03、AU-05）：§6.3 追踪 JSONL 围栏由 `json` 改为 `jsonl`（内容两行不变）；§4.2 XML 残留清单示例的三个占位 id 换为完整合法 UUID v4（`app-uuid` → `0f6f1a2b-3c4d-4e5f-8a9b-0c1d2e3f4a5b`、`c-uuid` → `7c9e2d41-5b6a-4f30-9d8e-1a2b3c4d5e6f`、`c-uuid2` → `9a8b7c6d-5e4f-4a3b-8c2d-1e0f2a3b4c5d`），元素/属性/汇总数值未改，并补注「示例 id 为完整 UUID v4、不使用占位写法」 |
| 2026-12-30 | v0.1.0 | 高见远 | **T06 解阻同步（B-05、N-07、D7、D5/D6）**：§2.5 `CleanupItem.locked`/`selected` 注释补全口径（`locked` = 禁止级不可勾选；`selected` 默认式见 §3.4）；§2.6 `TraceRecord.resolved` 注释按 D7 改为「不作为默认勾选，但以 `CleanupItem{selected:false}` 进入清理清单」；§3.4 删除 `critical && locked` 的等级 3 矛盾，改为 `critical && !locked`；§4.2 的 `partial_path` 条目口径按 D7 改写（进清单、默认不勾选、可人工勾选）；§6.1 `apps_cache` / `startup_cache` 增列 `source_fingerprint TEXT NOT NULL`，写入约定改 `INSERT … ON CONFLICT(id) DO UPDATE`；§6.5 增补 `source_fingerprint` 数据字典行；§9 增补权限/便携两行依据 |

## 目录

- [1. 通用约定](#1-通用约定)
- [2. 核心类型（Rust 定义）](#2-核心类型rust-定义)
  - [2.1 AppGroup / AppSource](#21-appgroup--appsource)
  - [2.2 InstalledApp](#22-installedapp)
  - [2.3 DedupKey（去重键，对应 PRD FR-01 规则 3 与架构复核 F-01）](#23-dedupkey去重键对应-prd-fr-01-规则-3-与架构复核-f-01)
  - [2.4 StartupEntry](#24-startupentry)
  - [2.5 CleanupItem](#25-cleanupitem)
  - [2.6 TraceSession / TraceRecord](#26-tracesession--tracerecord)
  - [2.7 UninstallSession / 状态机 / 日志条目](#27-uninstallsession--状态机--日志条目)
  - [2.8 PendingDeleteEntry（重启后延迟删除队列）](#28-pendingdeleteentry重启后延迟删除队列)
  - [2.9 AppConfig（配置文件与应用内设置）](#29-appconfig配置文件与应用内设置)
  - [2.10 BatchJob](#210-batchjob)
  - [2.11 ExportPayload（导出内容）](#211-exportpayload导出内容)
- [3. 枚举与业务规则](#3-枚举与业务规则)
  - [3.1 去重与来源聚合（FR-01 规则 3、AC-01-2）](#31-去重与来源聚合fr-01-规则-3ac-01-2)
  - [3.2 分组判定优先级（AppGroup）](#32-分组判定优先级appgroup)
  - [3.3 风险分级判定表（FR-05 规则 3、NFR-04）](#33-风险分级判定表fr-05-规则-3nfr-04)
  - [3.4 默认勾选与保护规则（AC-05-2、AC-05-3）](#34-默认勾选与保护规则ac-05-2ac-05-3)
  - [3.5 规则 ID 表（可测试、可日志追溯）](#35-规则-id-表可测试可日志追溯)
- [4. 导出与文本格式](#4-导出与文本格式)
  - [4.1 HTML 列表报告（FR-08 规则 1、AC-08-1）](#41-html-列表报告fr-08-规则-1ac-08-1)
  - [4.2 XML 残留清单（FR-08 规则 2、AC-08-2）](#42-xml-残留清单fr-08-规则-2ac-08-2)
  - [4.3 CSV（可选，ExportFormat::Csv，与 HTML 同数据源）](#43-csv可选exportformatcsv与-html-同数据源)
  - [4.4 脱敏与转义规则（NFR-04、R-12）](#44-脱敏与转义规则nfr-04r-12)
- [5. 删除顺序与呈现顺序](#5-删除顺序与呈现顺序)
  - [5.1 执行阶段固定顺序（ADR-009；CleanupPlan.stages）](#51-执行阶段固定顺序adr-009cleanupplanstages)
  - [5.2 复核树呈现顺序（wizard-review-tree）](#52-复核树呈现顺序wizard-review-tree)
- [6. 存储 schema](#6-存储-schema)
  - [6.1 SQLite DDL（PRAGMA user_version = 1）](#61-sqlite-ddlpragma-user_version--1)
  - [6.2 config.json 示例（默认值）](#62-configjson-示例默认值)
  - [6.3 追踪 JSONL（trace\<session_id>.jsonl，每行一条 TraceRecord）](#63-追踪-jsonltracesession_idjsonl每行一条-tracerecord)
  - [6.4 HTML 报告字段清单（与 §4.1 对应）](#64-html-报告字段清单与-41-对应)
  - [6.5 数据字典：SQLite 列 ↔ Rust 字段对照](#65-数据字典sqlite-列--rust-字段对照)
- [7. 数据生命周期与清理策略](#7-数据生命周期与清理策略)
- [8. 示例数据（字段与类型、枚举序列化名一致）](#8-示例数据字段与类型枚举序列化名一致)
  - [8.1 InstalledApp（Apps 分组，含双来源）](#81-installedappapps-分组含双来源)
  - [8.2 InstalledApp（Store 分组，大小不可用）](#82-installedappstore-分组大小不可用)
  - [8.3 StartupEntry](#83-startupentry)
  - [8.4 CleanupItem（safe，追踪来源，已删除）](#84-cleanupitemsafe追踪来源已删除)
  - [8.5 CleanupItem（critical + locked，命中受保护路径）](#85-cleanupitemcritical--locked命中受保护路径)
  - [8.6 CleanupItem（Service，critical，含原状态）](#86-cleanupitemservicecritical含原状态)
  - [8.7 TraceSession](#87-tracesession)
  - [8.8 UninstallSession + UninstallLogEntry（节选）](#88-uninstallsession--uninstalllogentry节选)
  - [8.9 PendingDeleteEntry](#89-pendingdeleteentry)
  - [8.10 BatchJob](#810-batchjob)
  - [8.11 ExportPayload（ExportFormat::Csv + ExportModule::AppList，即 format=csv、module=app_list 的示例）](#811-exportpayloadexportformatcsv--exportmoduleapplist即-formatcsvmoduleapp_list-的示例)
- [9. 与其它文档的对应关系](#9-与其它文档的对应关系)

---

---

## 1. 通用约定

| 项 | 约定 | 说明 |
| --- | --- | --- |
| 字节大小 | `u64`，单位字节 | 注册表 `EstimatedSize`（KB）换算为 `value * 1024`；未知用 `Option<u64>::None`，不用 `0` 冒充 |
| 时间戳 | `i64`，**UTC Unix 秒**；`0` 表示未知 | 显示时按系统区域格式化；注册表 `InstallDate`（`YYYYMMDD` 字符串）解析为该日 UTC 00:00:00；解析失败置 `None` 并记 Warn |
| 路径 | 一律 `String` 保存**已规范化的 Windows 路径**（`GetFullPathNameW` + `GetLongPathNameW`，超过 259 字符加 `\\?\` 前缀），分隔符 `\`，保留原始大小写用于显示 | 比较/去重/白名单匹配前统一走 `normalize_path_for_compare()`（小写化 + 去尾 `\` + 长路径前缀剥离） |
| 注册表键路径 | 全限定字符串，以根缩写开头：`HKLM\`、`HKCU\`、`HKCR\`、`HKU\`、`HKCC\` | 视图差异由前缀标注：64 位视图无后缀，32 位视图在键路径末尾保留 `WOW6432Node`（真实路径，不虚构视图标记） |
| 错误码 | `String`，形如 `0x80070005`（HRESULT / Win32 错误码十六进制大写入库）+ 语义枚举 `ErrorKind` | 日志与数据库存 `code` + `kind`；UI 只展示人话与建议（`docs/ARCHITECTURE.md` §9.7） |
| 标识符 | `AppId` / `CleanupId` / `SessionId` / `TraceSessionId` 均为 `String`（RFC 4122 小写连字符格式：`8-4-4-4-12`）；`Seq` 为自增 `u32` | **不引入 `uuid` crate**：`AppId` 为确定性 ID（由去重键哈希生成，规则见 §3.1），其余 ID 按 `/dev/urandom` 等价源（`BCryptGenRandom`）取 16 字节后置版本/变体位并按 RFC 4122 格式化；算法见 §3.1 |
| 序列化 | `serde`；JSON 字段名 `snake_case`；枚举以字符串序列化；`Option` 字段序列化为 `null`（不省略），本地缓存可省略（`skip_serializing_if`） | 数据库用同名字段；导出 XML 元素名见 §5.4 |
| 文本归一化 | `normalize_name()`：`trim`、去零宽字符、全角转半角、折叠连续空白、小写化（ASCII + Unicode `to_lowercase`） | 用于搜索、去重、风险判定；**不**用于显示 |
| 面向用户的文案 | 全部走 i18n 键（`docs/UI-UX-SPEC.md` §8），数据模型只保存键与参数 | NFR-06 |

---

## 2. 核心类型（Rust 定义）

> 说明：以下为 `crates/uninstaller-core/src/types/` 的目标定义，字段顺序即 JSON 序列化顺序。所有结构体均为「数据 + 不变量」，行为在服务层（`docs/ARCHITECTURE.md` §7.2）。

### 2.1 `AppGroup` / `AppSource`

```rust
/// 四类分组（PRD FR-01 规则 1）。Win7 无 Store 分组。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppGroup {
    Apps,      // 桌面应用：注册表卸载键、Windows Installer 等常规来源
    System,    // 系统更新与组件：多为 Microsoft 发布
    Hidden,    // 隐藏项：SystemComponent=1 或设计为不供常规卸载
    Store,     // Microsoft Store Apps（Appx/MSIX，Win8+）
}

/// 单个应用条目的来源类型（一个条目可聚合多个来源）。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppSourceKind {
    RegistryUninstall64, // HKLM/HKCU 64 位视图 Uninstall 键
    RegistryUninstall32, // Wow6432Node Uninstall 键
    MsiProduct,          // MsiEnumProductsW 枚举的 Windows Installer 产品
    MsiInstallProperties,// Classes\Installer\UserData\*\Products\*\InstallProperties
    AppxPackage,         // PackageManager / Appx 注册表
    Manual,              // 用户手动添加或自定义条目（Batch Remove Entries 之后的记录）
}

/// 一条来源记录（去重后聚合进 InstalledApp.source_keys / sources）。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppSource {
    pub kind: AppSourceKind,
    /// 来源唯一键：注册表键路径、MSI ProductCode、Appx PackageFullName
    pub source_key: String,
    /// 该来源是否被权限/编码问题降级读取
    pub limited_access: bool,
}
```

### 2.2 `InstalledApp`

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstalledApp {
    pub id: String,                        // AppId（由 DedupKey 确定性生成，见 §3.1 第 5 条）
    pub group: AppGroup,
    pub display_name: String,              // 原始显示名（不归一化）
    pub display_name_norm: String,         // normalize_name(display_name)，搜索/去重/排序用
    pub display_version: Option<String>,
    pub publisher: Option<String>,
    pub publisher_norm: Option<String>,
    pub install_date: Option<i64>,         // UTC Unix 秒（由 InstallDate YYYYMMDD 解析）
    pub update_date: Option<i64>,          // 由来源键最后写入时间或 InstallProperties.ModifyDate 推算
    pub size_bytes: Option<u64>,
    pub size_is_estimated: bool,           // true = 目录递归求和/启发式估算；false = 注册表 EstimatedSize
    pub size_unavailable_reason: Option<SizeUnavailable>, // 目录不存在/不可读/权限受限
    pub install_location: Option<String>,  // 已规范化路径
    pub uninstall_command: Option<String>, // 仅内部使用：绝不进入 HTML/XML/CSV 导出（见 §4.4）
    pub quiet_uninstall_command: Option<String>,
    pub uninstall_command_sanitized: Option<String>, // 脱敏摘要（仅显示/日志用，如 "msiexec.exe /x {GUID}"）
    pub modify_command: Option<String>,    // ModifyPath（如有）
    pub product_code: Option<String>,      // MSI ProductCode（{GUID}）或 Appx PackageFamilyName
    pub icon_cache_key: Option<String>,    // "sha256:<hex 前 16 位>:<size>"，规则见 §3.1 第 6 条
    pub has_icon: bool,
    pub system_component: bool,            // SystemComponent=1
    pub no_remove: bool,                   // NoRemove=1（PRD FR-01 数据源字段）
    pub no_modify: bool,
    pub hidden: bool,                      // Hidden 分组判定结果（§4.1）
    pub traced: bool,                      // 存在 Install Tracker 记录（FR-10）
    pub recent_install: bool,              // install_date 在最近 30 天内（FR-01 规则 6）
    pub forced_only: bool,                 // 仅允许强制卸载（如 Microsoft Edge，规则 §4.3）
    pub limited_access: bool,              // 读取被权限拒绝（FR-01 异常分支）
    pub registry_key_path: Option<String>, // 主卸载键（Ctrl+R 跳转目标）
    pub install_location_exists: bool,
    pub homepage_url: Option<String>,      // URLInfoAbout
    pub help_url: Option<String>,          // URLInfoHelp / URLUpdateInfo
    pub sources: Vec<AppSource>,           // 至少 1 条；多来源保留标签
    pub source_keys: Vec<String>,          // 去重键聚合（与 sources.source_key 对齐）
    pub is_appx: bool,
    pub architecture: Option<AppArch>,     // x86 / x64 / arm64 / neutral（Appx 可取）
    pub scanned_at: i64,                   // 本条记录扫描时间
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeUnavailable { PathMissing, AccessDenied, NotADirectory, EnumerationLimit }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppArch { X86, X64, Arm64, Neutral }
```

**不变量**

1. `sources.len() >= 1` 且 `source_keys.len() == sources.len()`。
2. `group == Store` 当且仅当 `is_appx == true`。
3. `hidden == true` ⇒ `group == Hidden`；`system_component == true` 时 `group != Apps`。
4. `size_bytes.is_none()` ⇒ `size_unavailable_reason.is_some()`；`size_bytes.is_some()` 时 `size_unavailable_reason.is_none()`。
5. `uninstall_command` 为 `None` 且 `product_code` 为 `None` 且 `!is_appx` ⇒ `forced_only` 必须为 `true`（无卸载通道，只能强制删除）。
6. `id` 在一次扫描周期内稳定：由 `DedupKey` 派生（同一应用重复扫描得到同一 `id`，见 §4.1）。

### 2.3 `DedupKey`（去重键，对应 PRD FR-01 规则 3 与架构复核 F-01）

```rust
/// 去重键：不包含「来源键」，否则 32/64 位视图与 HKCU/HKLM 的同名条目永不合并。
/// 来源键集合保留在 InstalledApp.sources / source_keys 中，作为多来源标签。
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct DedupKey {
    pub display_name_norm: String, // normalize_name(DisplayName)
    pub publisher_norm: String,    // normalize_name(Publisher)，缺失为空串
    pub anchor: DedupAnchor,       // 第三段锚点
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum DedupAnchor {
    ProductCode(String),  // 优先：MSI ProductCode 或 Appx PackageFamilyName
    InstallLocation(String), // 次优：normalize_path_for_compare(InstallLocation)
    None,                 // 兜底：仅 (名称, 发布者) 相同即视为同一应用
}
```

> 与 PRD FR-01 规则 3 的字面差异见 `docs/ARCHITECTURE.md` §14 F-01；实现时以本节为准，并在 PRD 回写后保持一致。

### 2.4 `StartupEntry`

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StartupEntry {
    pub id: String,                          // 稳定 ID：hash(source, source_key, name)
    pub name: String,                        // 显示名（Run 值名 / 快捷方式名 / 任务名 / 包名）
    pub publisher: Option<String>,
    pub command: String,                     // 原始命令行；解析失败时保留原文（FR-11 异常分支）
    pub command_parsed: Option<ParsedCommand>,// { exe, args, resolved_exe_exists }
    pub source: StartupSource,
    pub source_key: String,                  // 注册表键路径 / .lnk 路径 / 任务路径 / 包族名
    pub scope: StartupScope,                 // 作用范围：当前用户 / 所有用户 / 系统
    pub enabled: bool,
    pub enabled_mechanism: EnableMechanism,  // 见下
    pub trigger: Option<String>,             // 任务计划触发描述（如 "At log on"，原文）
    pub icon_cache_key: Option<String>,
    pub limited_access: bool,                // HKLM/系统任务无权限读写
    pub managed_by_tool: bool,               // true = 由本工具托管禁用（Win7 降级路径）
    pub raw_value_kind: Option<String>,      // 注册表值类型（REG_SZ / REG_EXPAND_SZ）
    pub unsigned_or_suspicious: bool,        // 仅为来源提示，不做安全判定结论
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupSource {
    RunKey,               // HKLM/HKCU Run / RunOnce（含 WOW6432Node）
    StartupFolder,        // 启动文件夹 .lnk
    ScheduledTask,        // 任务计划（登录/启动/会话状态触发）
    UwpStartup,           // UWP 启动任务（尽力探测）
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupScope { CurrentUser, AllUsers, System }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnableMechanism {
    StartupApproved,   // Win8+：Explorer\StartupApproved\* 的 REG_BINARY 首字节
    ScheduledTaskFlag, // 任务计划 IRegisteredTask::put_Enabled
    ToolManaged,       // Win7：本工具托管（移入自有备份键）
    AlwaysEnabled,     // 只读/无法禁用（受限或系统项）
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParsedCommand { pub exe: String, pub args: Vec<String>, pub resolved_exe_exists: bool }
```

### 2.5 `CleanupItem`

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CleanupItem {
    pub id: String,                  // CleanupId（UUID）；批量合并后仍保留唯一 ID
    pub kind: CleanupKind,
    pub path_or_key: String,         // 绝对路径（kind=File/Directory）或全限定注册表键/服务名/CLSID
    pub value_name: Option<String>,  // 注册表值名（kind=RegistryValue 时）
    pub origin: CleanupOrigin,       // traced / heuristic
    pub rule_id: String,             // 规则或追踪来源 ID，如 "risk.traced-exact" / "heur.basedir"
    pub reason: String,              // i18n 键（如 "cleanup.reason.inside_install_path"）+ 参数在 reason_args
    pub reason_args: Vec<String>,
    pub risk: RiskLevel,             // safe / caution / critical
    pub locked: bool,                // true = 命中保护表/用户排除列表（禁止级：不可勾选、不可执行，只能查看原因）
    pub selected: bool,              // 复核树勾选状态；默认 = (risk==safe) && !locked && !matched_protected_publisher && !matched_user_exclusion（§3.4）
    pub owner_app_id: String,        // 归属应用（批量合并后用于分组显示）
    pub owner_app_name: String,
    pub trace_session_id: Option<String>, // 来源追踪会话（origin=traced 时必有）
    pub size_bytes: Option<u64>,     // 文件项字节数；目录为估算和；注册表项为 None
    pub exists_at_scan: bool,
    pub backup_ref: Option<String>,  // 备份相对路径（注册表 .reg 文件 / 隔离区条目）
    pub error_code: Option<String>,  // 执行后错误码（0x 十六进制）
    pub error_kind: Option<ErrorKind>,
    pub result: OpResult,            // pending / done / failed / skipped_by_user / deferred_reboot / not_found
    pub service_original_state: Option<ServiceSnapshot>, // 服务/驱动项的原状态
    pub duplicate_of: Option<String>,// 合并去重时指向被合并的同路径项（保留溯源）
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupKind {
    File, Directory, RegistryKey, RegistryValue,
    Service, Driver, ComObject, FileAssociation, Shortcut, ScheduledTask,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupOrigin { Traced, Heuristic }   // 序列化为 "traced" / "heuristic"（PRD FR-05 规则 1）

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel { Safe, Caution, Critical } // PRD FR-05 规则 3：safe / caution / critical

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpResult { Pending, Done, Failed, SkippedByUser, DeferredReboot, NotFound }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ServiceSnapshot {
    pub service_name: String, pub display_name: Option<String>,
    pub start_type: String,      // boot / system / auto / manual / disabled / unknown
    pub state: String,           // running / stopped / stop_pending / unknown
    pub image_path: Option<String>, pub is_driver: bool,
    pub dependents: Vec<String>, // 依赖该服务的服务名（EnumDependentServicesW）
}
```

### 2.6 `TraceSession` / `TraceRecord`

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TraceSession {
    pub session_id: String,          // 追踪会话 ID（UUID）
    pub app_id: Option<String>,      // 关联的 InstalledApp.id（会话结束后匹配；未匹配为 None）
    pub app_name_hint: Option<String>,
    pub setup_path: Option<String>,  // 被追踪的安装程序路径
    pub setup_args: Vec<String>,     // 脱敏后的参数
    pub install_log_ref: Option<String>, // /install_log 指定的日志文件（相对数据根或用户路径，脱敏记录）
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub root_pid: u32,
    pub root_pid_created_at: i64,    // PID 复用校验
    pub provider: TraceProviderKind, // EtwModern / EtwNtKernelLogger / Minifilter
    pub degraded: bool,              // 覆盖度不足（Win7 等）
    pub degradations: Vec<DegradeReason>,
    pub record_count: u32,
    pub nested_children: Vec<u32>,   // 纳入会话的子安装器根 PID
    pub appended_to: Option<String>, // 追加模式：指向被追加的父会话 ID（PRD FR-10 规则 4）
    pub status: TraceSessionStatus,  // running / closed / aborted
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceProviderKind { EtwModern, EtwNtKernelLogger, Minifilter }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceSessionStatus { Running, Closed, Aborted }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DegradeReason {
    IncompleteFields,     // 旧系统事件字段缺失
    SessionOccupied,      // NT Kernel Logger 会话被占用
    DriverUnavailable,    // minifilter 未签名/未安装
    PolicyDisabled,       // 系统策略禁用 ETW
    PartialPath,          // 部分事件无法还原路径
    AccessDenied,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TraceRecord {
    pub record_id: String,             // UUID
    pub session_id: String,
    pub seq: u32,                      // 会话内自增
    pub ts: i64,                       // UTC Unix 秒（事件时间）
    pub ts_ms: u16,                    // 毫秒部分（0..999），用于同秒事件排序
    pub op: TraceOp,                   // Create / Write / Rename / Delete
    pub target: TraceTarget,           // File / Directory / RegistryKey / RegistryValue
    pub path: String,                  // 已规范化路径或注册表键；未解析时为原始相对名
    pub value_name: Option<String>,    // 注册表值名
    pub old_path: Option<String>,      // Rename 源路径
    pub pid: u32,
    pub tid: u32,
    pub process_name: Option<String>,
    pub parent_id: Option<String>,     // 嵌套合并：指向派生该进程的 Create 记录 record_id
    pub role: TraceRole,               // RootInstaller / ChildInstaller / ServiceHost / Other
    pub resolved: bool,                // false = partial path（不作为默认勾选；按 D7 仍以 CleanupItem{selected:false} 进入清理清单，可人工勾选，见 §4.2）
    pub resolved_partial: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceOp { Create, Write, Rename, Delete }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceTarget { File, Directory, RegistryKey, RegistryValue }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceRole { RootInstaller, ChildInstaller, ServiceHost, Other }
```

**嵌套合并与追加语义（PRD FR-10 规则 4、AC-10-2）**

1. 子安装器（父链来源于根进程的进程）的事件沿用同一 `session_id`，`parent_id` 指向其 `Create` 记录，`role=ChildInstaller`。
2. 同一 `session_id` 重复启动（安装器自重启）→ 复用会话、追加记录，`seq` 继续递增；不改写既有记录。
3. 相同 `path + value_name + op` 在一个会话内**不合并为单条**（保留全时序），但生成清理清单时按 `path` 去重（`docs/ARCHITECTURE.md` §9.2）。
4. `/install_log` 指定的日志文件仅作参考归属，不解析为事件（避免依赖第三方日志格式）。

### 2.7 `UninstallSession` / 状态机 / 日志条目

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UninstallSession {
    pub session_id: String,
    pub kind: SessionKind,           // Uninstall / ForceRemoval / BatchUninstall / BatchForceRemoval / BatchRemoveEntries
    pub target_app_ids: Vec<String>,
    pub target_app_names: Vec<String>,
    pub state: UninstallState,
    pub started_at: i64,
    pub ended_at: Option<i64>,
    pub trace_session_ids: Vec<String>,   // 参与本次清理的追踪会话
    pub items: Vec<CleanupItem>,          // 复核清单（含勾选与结果）
    pub uninstaller_run: Option<UninstallerRun>, // 自带卸载器执行记录（强制卸载为 None）
    pub counts: SessionCounts,            // 汇总：total / safe / caution / critical / done / failed / skipped / deferred
    pub reboot_required: bool,
    pub log_ref: Option<String>,          // 日志文件相对路径
    pub exported_xml_ref: Option<String>, // 复核清单 XML（若导出）
    pub terminated_processes: Vec<ProcessRef>, // 用户确认终止的进程
    pub elevated: bool,                   // 本次会话是否在管理员权限下执行
    pub portable_mode: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind { Uninstall, ForceRemoval, BatchUninstall, BatchForceRemoval, BatchRemoveEntries }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UninstallState {
    Idle, ProcessCheck, RunningUninstaller, Scanning, Review, Deleting,
    RebootPending, Done, Failed, Cancelled,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UninstallerRun {
    pub command_kind: UninstallCommandKind, // Quiet / Msi / Standard / Raw
    pub command_sanitized: String,          // 脱敏后的命令行（不含口令等参数）
    pub started_at: i64, pub ended_at: Option<i64>,
    pub exit_code: Option<i32>,
    pub timed_out: bool, pub terminated_by_user: bool, pub job_terminated: bool,
    pub timeout_secs: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UninstallCommandKind { Quiet, Msi, Standard, Raw }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SessionCounts {
    pub total: u32, pub safe: u32, pub caution: u32, pub critical: u32,
    pub done: u32, pub failed: u32, pub skipped: u32, pub deferred: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UninstallLogEntry {
    pub seq: u32,                 // 会话内严格递增（AC-04-3 / AC-08-3 的排序依据）
    pub ts: i64, pub ts_ms: u16,
    pub session_id: String,
    pub op: LogOp,                // 操作类型（见枚举）
    pub target: String,           // 目标（路径 / 键 / 服务名 / URL / 进程）
    pub target_kind: Option<String>,
    pub result: LogResult,        // attempt / success / failure / skipped / info / warn
    pub error_code: Option<String>,// 0x 十六进制
    pub error_kind: Option<ErrorKind>,
    pub message_key: String,      // i18n 键
    pub message_args: Vec<String>,
    pub explanation: Option<String>, // 人类可读解释（i18n 渲染后固化，便于导出可读日志）
    pub attempt: u16,             // 同一目标的第几次尝试（延迟删除重试会 >1）
    pub elapsed_ms: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogOp {
    Scan, ProcessCheck, TerminateProcess, RunUninstaller, TimeoutDecision,
    Unpin, ServiceStop, ServiceDelete, RegBackup, RegDelete, FileDelete, DirDelete,
    PendingSchedule, PendingCleanup, StartupToggle, StartupDelete, StartupAdd,
    ExportHtml, ExportXml, ExportCsv, TraceStart, TraceStop, ConfigChange, Elevation, Internal,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogResult { Attempt, Success, Failure, Skipped, Info, Warn }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    AccessDenied, SharingViolation, NotFound, AlreadyExists, ServiceRunning,
    DiskFull, InvalidData, UnsupportedOs, Cancelled, Timeout, Protected, Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcessRef { pub pid: u32, pub name: String, pub image_path: Option<String>, pub terminated: bool }
```

### 2.8 `PendingDeleteEntry`（重启后延迟删除队列）

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PendingDeleteEntry {
    pub id: String,                    // UUID
    pub session_id: Option<String>,    // 归属卸载会话（可空：来自启动项/其他流程）
    pub kind: PendingKind,             // File / Directory / RegistryKey / Service
    pub path_or_key: String,           // 已规范化绝对路径（\\?\ 前缀按需）或注册表键/服务名
    pub depth: u16,                    // 目录深度（删除排序用：深者先删）
    pub native_registered: bool,       // 是否已调用 MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)
    pub state: PendingState,           // queued / retried / done / failed / expired
    pub attempts: u16,
    pub last_error: Option<String>,    // 0x 错误码
    pub error_kind: Option<ErrorKind>,
    pub first_failed_at: i64,
    pub completed_at: Option<i64>,
    pub note: Option<String>,          // 如 "in-use by PID 1234 (explorer.exe)"
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingKind { File, Directory, RegistryKey, Service }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PendingState { Queued, Retried, Done, Failed, Expired }
```

**不变量**：`kind == File` 或 `Directory` 才可 `native_registered = true`（目录不依赖原生机制，见 `docs/ARCHITECTURE.md` §9.3）；`state == Done` ⇒ `completed_at.is_some()`。

### 2.9 `AppConfig`（配置文件与应用内设置）

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppConfig {
    pub schema_version: u32,                 // 当前 1；低于当前值触发迁移
    pub language: Language,                  // zh-CN / zh-Hant / en（枚举校验，非法回退 ZhCn）
    pub theme: ThemeMode,                    // light / dark / system
    pub toolbar_position: ToolbarPosition,   // top / bottom / side
    pub show_secondary_toolbar: bool,        // 次级工具栏可隐藏
    pub sorting: SortState,                  // { field, direction }
    pub columns: ColumnLayout,               // 列宽与可见性（按视图分开：uninstaller / startup）
    pub window: WindowState,                 // { width, height, maximized, detail_panel_width }
    pub timeouts: Timeouts,                  // { uninstaller_secs, trace_secs, size_estimate_ms }
    pub logging: LoggingConfig,              // { level, retention_sessions }
    pub cleanup: CleanupConfig,              // { quarantine_files, backup_registry, confirm_critical_typing }
    pub exclusions: Exclusions,              // { paths, publishers, key_patterns }
    pub scan: ScanConfig,                    // { recent_install_days, include_store, size_depth_limit, size_entry_limit }
    pub ui: UiConfig,                        // { row_height, show_estimated_marker, confirm_on_exit }
    pub network: NetworkConfig,              // { browser_jumps_enabled }（关闭后 Ctrl+W/Ctrl+G 提示禁用）
    pub tracing: TracingConfig,              // { enabled, prefer_driver_enhancement, keep_sessions }
    pub telemetry: TelemetryConfig,          // { enabled: false }（不可开启，仅占位以满足「明确关闭」语义）
    pub auto: AutoConfig,                    // { single_instance: true, internal: {} }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language { #[serde(rename = "zh-CN")] ZhCn, #[serde(rename = "zh-Hant")] ZhHant, #[serde(rename = "en")] En }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode { Light, Dark, System }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolbarPosition { Top, Bottom, Side }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SortState { pub field: SortField, pub direction: SortDirection }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortField { Name, Size, InstallDate, UpdateDate }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection { Ascending, Descending }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColumnLayout { pub name_px: f32, pub size_px: f32, pub installed_px: f32, pub traced_px: f32 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WindowState { pub width: f32, pub height: f32, pub maximized: bool, pub detail_panel_px: f32 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Timeouts { pub uninstaller_secs: u32, pub trace_secs: u32, pub size_estimate_ms: u32 }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel { Error, Warn, Info, Debug }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoggingConfig { pub level: LogLevel, pub retention_sessions: u32 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CleanupConfig { pub quarantine_files: bool, pub backup_registry: bool, pub confirm_critical_typing: bool }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Exclusions { pub paths: Vec<String>, pub publishers: Vec<String>, pub key_patterns: Vec<String> }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanConfig { pub recent_install_days: u32, pub include_store: bool, pub size_depth_limit: u32, pub size_entry_limit: u32 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UiConfig { pub row_height: f32, pub show_estimated_marker: bool, pub confirm_on_exit: bool }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetworkConfig { pub browser_jumps_enabled: bool }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TracingConfig { pub enabled: bool, pub prefer_driver_enhancement: bool, pub keep_sessions: u32 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TelemetryConfig { pub enabled: bool }   // 恒为 false（NFR-08：不采集遥测）

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AutoConfig { pub single_instance: bool }
```

**默认值**（`AppConfig::default()`，与 `docs/ARCHITECTURE.md` §9.6、UI 规范保持一致）：`schema_version=1`、`language` 首次启动跟随系统语言（不在配置文件时由探测决定，落盘后即固定该值）、`theme=System`、`toolbar_position=Top`、`columns={name_px:320,size_px:110,installed_px:130,traced_px:72}`、`timeouts={uninstaller_secs:600, trace_secs:1800, size_estimate_ms:2000}`、`logging={level:Info, retention_sessions:10}`、`cleanup={quarantine_files:false, backup_registry:true, confirm_critical_typing:true}`、`scan={recent_install_days:30, include_store:true, size_depth_limit:8, size_entry_limit:50000}`、`ui={row_height:40.0, show_estimated_marker:true, confirm_on_exit:false}`、`network={browser_jumps_enabled:true}`、`tracing={enabled:true, prefer_driver_enhancement:false, keep_sessions:20}`、`telemetry={enabled:false}`、`auto={single_instance:true}`。

**枚举校验规则（FR-09 规则 3）**：`language` 反序列化失败（未知代码、大小写变体、空串）时由 `ConfigService::load()` 捕获并按 `ZhCn` 处理，同时写 Warn 日志与保留 `config.corrupt.<ts>.json`（不静默覆盖原文件）。`theme`、`toolbar_position`、`sort field/direction` 同样回退默认值并记 Warn。

**配置内不落绝对路径**（ADR-004）：`exclusions.paths` 为用户输入的**用户级路径**，允许绝对路径（属用户数据，不参与便携迁移）；系统路径（日志、缓存、备份、隔离区）一律由运行时根据数据根计算，不写入配置文件。

### 2.10 `BatchJob`

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchJob {
    pub job_id: String,
    pub kind: BatchKind,                  // BatchUninstall / BatchForceRemoval / BatchRemoveEntries
    pub targets: Vec<BatchTarget>,        // 有序目标列表
    pub merged_plan: Option<Vec<CleanupItem>>, // 合并去重后的复核清单（BatchUninstall/ForceRemoval）
    pub state: BatchState,                // Idle / Reviewing / Running / Paused / Cancelled / Finished
    pub current_index: u32,
    pub results: Vec<BatchTargetResult>,
    pub counts: SessionCounts,
    pub started_at: Option<i64>, pub ended_at: Option<i64>,
    pub concurrency: u8,                  // 固定 1（串行，见 ADR-009），字段保留用于未来调整
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchTarget { pub app_id: String, pub name: String, pub group: AppGroup, pub forced_only: bool }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchKind { BatchUninstall, BatchForceRemoval, BatchRemoveEntries }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchState { Idle, Reviewing, Running, Paused, Cancelled, Finished }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchTargetResult {
    pub app_id: String, pub name: String, pub outcome: TargetOutcome,
    pub session_id: Option<String>, pub error_code: Option<String>, pub note: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetOutcome { Success, Partial, Failed, Skipped, RoutedToForceRemoval }
```

**语义约束（PRD FR-07 规则 2）**：`BatchUninstall` 只接受 `group == Store` 的目标（其它返回 `TargetOutcome::Skipped` 并提示分流）；`BatchRemoveEntries` **不产生** `merged_plan`，不调用任何 `ProtectedOps` 写操作（AC-07-3）。`forced_only` 目标在执行前自动改为强制删除流程并记 `RoutedToForceRemoval`。

### 2.11 `ExportPayload`（导出内容）

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExportPayload {
    pub format: ExportFormat,          // Html / Xml / Csv
    pub module: ExportModule,          // AppList / StartupList / CleanupReview / Log
    pub generated_at: i64,
    pub app_version: String,           // "0.1.0"
    pub build: String,                 // "2612301639"
    pub locale: Language,
    pub machine: MachineInfo,          // { os_name, os_version, os_arch, is_elevated, portable_mode }
    pub apps: Vec<AppExportRow>,       // HTML/Csv：应用列表
    pub startups: Vec<StartupExportRow>,
    pub cleanup: Vec<CleanupExportRow>,// XML：复核清单
    pub summary: ExportSummary,        // { total, by_group, total_size_bytes, estimated_count }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat { Html, Xml, Csv }

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportModule { AppList, StartupList, CleanupReview, Log }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppExportRow {
    pub name: String, pub version: Option<String>, pub publisher: Option<String>,
    pub size_bytes: Option<u64>, pub size_is_estimated: bool, pub install_date: Option<i64>,
    pub group: AppGroup, pub source: String, pub traced: bool, pub recent_install: bool,
    // 注意：故意不含 uninstall_command / quiet_uninstall_command（PRD FR-08 规则 1、AC-08-1）
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StartupExportRow {
    pub name: String, pub publisher: Option<String>, pub command: String,
    pub source: StartupSource, pub scope: StartupScope, pub enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CleanupExportRow {
    pub kind: CleanupKind, pub path_or_key: String, pub value_name: Option<String>,
    pub origin: CleanupOrigin, pub risk: RiskLevel, pub selected: bool, pub locked: bool,
    pub rule_id: String, pub owner_app_name: String, pub size_bytes: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ExportSummary { pub total: u32, pub by_group: Vec<(String, u32)>, pub total_size_bytes: u64, pub estimated_count: u32 }
```

---

## 3. 枚举与业务规则

### 3.1 去重与来源聚合（FR-01 规则 3、AC-01-2）

1. 归一化：`display_name_norm = normalize_name(DisplayName)`；`publisher_norm = normalize_name(Publisher)`（缺失为 `""`）。
2. 锚点优先级：`ProductCode`（MSI ProductCode / Appx PackageFamilyName）> `install_location` 规范化路径 > 无锚点。
3. 键：`DedupKey { display_name_norm, publisher_norm, anchor }`；键相同即合并为同一 `InstalledApp`。
4. 合并策略（先出现者为主）：
   - 来源优先级 `MsiProduct / MsiInstallProperties` > `RegistryUninstall64` > `RegistryUninstall32` > `AppxPackage` > `Manual`；
   - 主记录字段为空而副记录非空时补齐（`display_version`、`publisher`、`install_location`、`size_bytes` 等），不覆盖已有非空值；
   - `sources` 追加去重（同 `source_key && kind` 只留一条）；`limited_access` 取逻辑或；`system_component` 取逻辑或；`no_remove` 取逻辑或。
5. 稳定 `AppId`：`AppId` 由 `DedupKey` 经 SHA-256 确定生成（**规则写死、可单测**，与 `docs/ARCHITECTURE.md` §15.4 完全一致），保证重复扫描与增量刷新后 ID 稳定（排序与选中状态不跳变）。生成算法如下：

```text
# 1) 归一化各段（不依赖 locale；实现见 norm()）
norm(s) = 去零宽字符(U+200B..U+200D, U+FEFF) → 全角转半角 → 去控制字符（含 U+001F）
          → 折叠连续空白为单个 U+0020 → trim → to_lowercase()   # 完整 NFKC 本轮不做，裁定见 docs/ARCHITECTURE.md:1543

# 2) 拼接 canonical_string（分隔符为单元分隔符 U+001F，字段数固定为 3）
canonical = norm(display_name) + U+001F + norm(publisher 或 "") + U+001F + anchor
anchor    = "pc:"  + upper(ProductCode / Appx PackageFamilyName)      若存在
          | "loc:" + normalize_path_for_compare(InstallLocation)      若存在
          | "none"                                                    两者皆缺

# 3) 哈希与格式化
h = sha256(canonical UTF-8 bytes)          # 32 字节
b = h[0..16]                               # 取前 16 字节
b[6] = (b[6] & 0x0F) | 0x40                # 版本位置 4
b[8] = (b[8] & 0x3F) | 0x80                # RFC 4122 变体位 10
AppId = hex_lower(b[0..4]) "-" hex_lower(b[4..6]) "-" hex_lower(b[6..8]) "-"
        hex_lower(b[8..10]) "-" hex_lower(b[10..16])
```

   - **空字段处理**：`publisher` 缺失时用空串占位（不写 `unknown`、不省略字段），保证字段数恒为 3，避免不同记录拼接出相同串。
   - **单测基准用例**（必须全部通过）：① `("Example Studio 2026", "Example Corp", pc:{GUID})` 与 `("  example   STUDIO 2026 ", "example corp", pc:{同一 GUID})` 产生**相同** `AppId`；② 同名称同发布者但一个有 ProductCode、一个只有安装路径 → **不同** `AppId`；③ 中文名 + 空发布者不 panic 且产出合法 UUID；④ 输入含 `U+200B`、全角空格、`U+001F` 时不产生分隔符注入（结果与清理后输入一致）。**基准用例按 §15.4 裁定口径（非完整 NFKC）执行**：连字（ﬁ）、带圈数字（①）、半角片假名等需兼容分解的字符不在覆盖范围（`docs/ARCHITECTURE.md:1543`）。
   - 其余 ID（`CleanupId`/`SessionId`/`TraceSessionId`/`RecordId`）为随机 v4：`BCryptGenRandom(16 字节)` → 同样置 `b[6]`/`b[8]` 位 → 同一格式化函数输出。
6. **派生哈希（截断位数写死）**：

| 用途 | 输入 | 输出 |
| --- | --- | --- |
| `icon_cache_key` | 以 `+` 连接的 4 段（图标源类型 + 规范化源路径 + 图标索引 + 尺寸档）UTF-8 | `sha256:<hex 前 16 位>:<size>`（如 `sha256:3f9a1c2b7d4e5f60:32`）；磁盘文件名 `<hex 前 16 位>_<size>.png` |
| 注册表备份文件名 | 键全路径 UTF-8 | `<seq>-<sha256 前 8 位>.reg`（如 `12-9ab3c4d5.reg`） |
| 图标内存 LRU 键 | 同 `icon_cache_key` | 容量按实际字节累计，上限 64MB |

7. 分组取合并后结论（见 §3.2），不因单条来源分歧产生两行。

### 3.2 分组判定优先级（`AppGroup`）

| 顺序 | 条件 | 分组 | 规则 ID |
| --- | --- | --- | --- |
| 1 | `is_appx == true`（Appx/MSIX 包） | `Store` | `group.store` |
| 2 | `system_component == true` 且（`uninstall_command == None` 或 `no_remove == true` 或 `no_modify == true`） | `Hidden` | `group.hidden` |
| 3 | `parent_key_name` 非空 或 `release_type` 含 `Update`/`Hotfix`/`Security Update`/`Service Pack` | `System` | `group.system-update` |
| 4 | `publisher` 归一化后属于 `{microsoft corporation, microsoft windows, microsoft® windows®}` 且（`system_component == true` 或 `name` 以 `Microsoft` 开头且属于系统组件清单） | `System` | `group.system-microsoft` |
| 5 | 其余 | `Apps` | `group.apps` |

- Win7 无 `Store` 能力时：`capabilities.store_apps == false`，`group-switcher` 不渲染 Store 选项；`Store` 分组不产生条目（不报错，FR-01 异常分支）。
- `hidden == true` 即 `group == Hidden`（§2.2 不变量 3）。

### 3.3 风险分级判定表（FR-05 规则 3、NFR-04）

首个命中即终止；判定输入来自 `CleanupItem` + 策略上下文（是否位于安装目录内、是否命中白名单、是否共享目录）。

| 顺序 | 条件 | `risk` | `locked` | 规则 ID |
| --- | --- | --- | --- | --- |
| 1 | 命中受保护路径 / 受保护注册表分支 / 用户排除列表 | `critical` | `true` | `risk.protected-hit` |
| 2 | 目标种类 ∈ {`Service`, `Driver`, `ScheduledTask`(系统路径)} 或 `ComObject` 指向 `System32`/`SysWOW64` 下 DLL 或 `RegistryKey` 为 `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\<.ext>\UserChoice` | `critical` | `false` | `risk.system-tier` |
| 3 | 位于共享目录（`Program Files\Common Files`、`ProgramData` 根下第一层、`Windows\Temp` 根）或匹配为模糊/子序列命中 | `caution` | `false` | `risk.shared-or-fuzzy` |
| 4 | `origin == traced` 且 `resolved == true` 且操作类型属于 Create/Write/Rename | `safe` | `false` | `risk.traced-exact` |
| 5 | 路径位于目标 `install_location` 子树内且名称/发布者精确匹配 | `safe` | `false` | `risk.install-path-exact` |
| 6 | 其余启发式命中（注册表空残留键、桌面/开始菜单快捷方式、`App Paths` 等） | `caution` | `false` | `risk.heuristic-other` |

分组/类型默认映射（当规则 2~6 都无更强证据时的保底值，供实现与测试对照）：

| `CleanupKind` | 保底 `risk` | 说明 |
| --- | --- | --- |
| `File` / `Directory`（安装路径内） | `safe` | 规则 5 |
| `File` / `Directory`（安装路径外、非共享目录） | `caution` | 规则 6 |
| `RegistryKey` / `RegistryValue`（目标应用自有卸载键、App Paths、自身 ProgID） | `safe` | 规则 5 |
| `RegistryKey`（共享分支下、Classes 全局键） | `caution` | 规则 3/6 |
| `Shortcut`（桌面/开始菜单指向目标 exe） | `safe` | 规则 5（unpin 在删除前执行，见 §5.1） |
| `Service` / `Driver` | `critical` | 规则 2 |
| `ComObject` | `critical`（系统级） / `caution`（应用自有 DLL 注册） | 规则 2 / 3 |
| `FileAssociation` | `caution`；`UserChoice` 为 `critical` | 规则 3 / 2 |
| `ScheduledTask` | `caution`（用户级） / `critical`（系统路径或 `\Microsoft\Windows\*`） | 规则 2 |

### 3.4 默认勾选与保护规则（AC-05-2、AC-05-3）

```text
selected = (risk == safe) && !locked && !matched_protected_publisher && !matched_user_exclusion
```

- 复核窗口打开时 `selected` 按上式初始化；用户改动仅作用于当前会话，不写回配置。
- `locked == true` 的项在 UI 中不可勾选（置灰 + `risk-badge` 说明原因），并在批量模式下同样不可勾选。
- `caution` 用户勾选 → 确认框二次确认；**`critical && !locked`** → 需在确认框**输入应用名**确认（`AppConfig.cleanup.confirm_critical_typing`）。`locked == true` 的项不可勾选（见上条），因此不存在「`critical && locked` 走输入应用名确认」的路径（旧表述已删除，与 `docs/ARCHITECTURE.md` §8.1 确认阶梯一致，B-05 已闭环）。
- **内置保护表不可被用户解除**；用户只能在 `AppConfig.exclusions` 追加自己的排除项。保护表内容见 `docs/ARCHITECTURE.md` §8.2。
- 受保护发布者（`Microsoft Corporation` 等）且分组为 `System` 的条目：其残留项 `matched_protected_publisher = true`。

### 3.5 规则 ID 表（可测试、可日志追溯）

| 规则 ID | 语义 | 触发位置 |
| --- | --- | --- |
| `rule.forced-only.microsoft-edge` | 发布者为 `Microsoft Corporation` 且名称匹配 `Microsoft Edge*` 或 `Microsoft Edge WebView2 Runtime`：仅提供强制卸载入口，不调用卸载器（PRD FR-04 规则 6、FR-06 规则 5） | 扫描后置 `forced_only = true` |
| `heur.basedir` | `install_location` 子树内残留 | 残留扫描 |
| `heur.name-keyword` | 程序名/发布者关键字匹配（`Program Files`、`ProgramData`、`AppData`、桌面、开始菜单、临时目录） | 残留扫描 |
| `heur.uninstall-leftover` | 卸载键为空壳或只剩 `SystemComponent` 残留 | 残留扫描 |
| `heur.app-paths` | `App Paths\<exe>` 指向目标 | 残留扫描 |
| `heur.classes-progid` | `HKCR` 下 ProgID / CLSID 指向目标 DLL | 残留扫描 |
| `heur.shell-extension` | `shellex\ContextMenuHandlers` 等指向目标 DLL | 残留扫描 |
| `heur.shortcut-target` | 快捷方式目标在 `install_location` 内 | 残留扫描 |
| `heur.service-image` | 服务 `ImagePath` 在 `install_location` 内 | 强制卸载扫描 |
| `heur.driver-image` | 驱动 `ImagePath` 在 `install_location` 内或位于目标目录 | 强制卸载扫描 |
| `heur.assoc-progid` | 文件关联 ProgID/OpenWith 指向目标 | 强制卸载扫描 |
| `heur.scheduled-task` | 任务计划动作路径位于 `install_location` 内 | 强制卸载 / 启动项扫描 |
| `trace.<op>.<target>` | 追踪记录生成（如 `trace.write.file`、`trace.create.registrykey`） | 追踪合并 |
| `suppressed.traced-duplicate` | 启发式结果被同路径追踪结果取代（合并去重） | 合并阶段 |

---

## 4. 导出与文本格式

### 4.1 HTML 列表报告（FR-08 规则 1、AC-08-1）

- 单文件、无外部依赖（内联 `<style>`、无外链字体/图片/脚本、无 `http` 资源引用），可直接离线打开。
- 页面结构：`<h1>` 标题（含模块名与生成时间）→ 元信息表（产品版本、build、系统版本、架构、运行模式、是否提权、条目数、总大小）→ 主表 → 页脚（生成时间与免责声明）。

| 列 | 来源字段 | 说明 |
| --- | --- | --- |
| Name | `AppExportRow.name` | 原样文本 |
| Version | `version` | 缺失显示 `—` |
| Publisher | `publisher` | 缺失显示 `—` |
| Size | `size_bytes` + `size_is_estimated` | 人类可读单位（按 locale），估算值加 `≈` 前缀 |
| Installed On | `install_date` | 本地化日期（`YYYY-MM-DD`），缺失显示 `—` |
| Group | `group` | 本地化分组名 |
| Source | `source` | 本地化来源类型（不含键全路径？含键路径，属可审计信息） |
| Traced | `traced` | `Yes/No`（本地化） |
| Recent | `recent_install` | 标记符号（文本，禁用 emoji） |

- 表格行排序与当前界面排序一致；分组信息通过 `Group` 列表达，不生成多份表格。
- **禁止导出**：`uninstall_command`、`quiet_uninstall_command`、`log` 明细、用户名、许可证密钥（AC-08-1、R-12）。

### 4.2 XML 残留清单（FR-08 规则 2、AC-08-2）

元素/属性结构（UTF-8，声明 `<?xml version="1.0" encoding="UTF-8"?>`，**不使用** DTD 与命名空间前缀）：

```xml
<?xml version="1.0" encoding="UTF-8"?>
<cleanup-review generated_at="1767225599" app_version="0.1.0" build="2612301639" locale="zh-CN">
  <application id="0f6f1a2b-3c4d-4e5f-8a9b-0c1d2e3f4a5b" name="Example App" publisher="Example Corp" version="1.2.3" install_location="C:\Program Files\Example">
    <summary total="2" safe="1" caution="1" critical="0" selected="1" deferred="0" />
    <items>
      <item id="7c9e2d41-5b6a-4f30-9d8e-1a2b3c4d5e6f" kind="directory" origin="traced" risk="safe" selected="true" locked="false"
            size_bytes="1024" rule_id="risk.traced-exact" exists_at_scan="true">
        <path>C:\Program Files\Example\cache</path>
        <reason key="cleanup.reason.inside_install_path" />
      </item>
      <item id="9a8b7c6d-5e4f-4a3b-8c2d-1e0f2a3b4c5d" kind="registry_value" origin="heuristic" risk="caution" selected="false" locked="false"
            rule_id="risk.heuristic-other" exists_at_scan="true">
        <key>HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\example.exe</key>
        <value_name></value_name>
        <reason key="cleanup.reason.app_paths" args="example.exe" />
      </item>
    </items>
  </application>
  <totals items="2" selected="1" size_bytes="1024" />
</cleanup-review>
```

| 元素 | 属性 | 类型/取值 | 说明 |
| --- | --- | --- | --- |
| `cleanup-review` | `generated_at` / `app_version` / `build` / `locale` | 整数 / 字符串 | 头部元信息 |
| `application` | `id` / `name` / `publisher` / `version` / `install_location` | 字符串 | 每个目标应用一组（批量导出时为多个，按目标顺序） |
| `summary` | `total` / `safe` / `caution` / `critical` / `selected` / `deferred` | 整数 | 该应用小计 |
| `items` | — | 容器 | — |
| `item` | `id` / `kind` / `origin` / `risk` / `selected` / `locked` / `size_bytes` / `rule_id` / `exists_at_scan` | 见 `CleanupKind`/`CleanupOrigin`/`RiskLevel`，布尔为 `true`/`false` | 属性值用序列化名，`risk` 为 `safe`/`caution`/`critical` |
| `item/path` | — | 文本（绝对路径或全限定注册表键/服务名/CLSID） | `kind ∈ {file, directory, shortcut, com_object, file_association, scheduled_task, service, driver}` 时使用 `path` 或 `key`（`registry_key`/`registry_value` 用 `key`） |
| `item/key` | — | 文本 | 注册表键路径 |
| `item/value_name` | — | 文本（可为空元素） | 注册表值名 |
| `item/reason` | `key` / `args` | i18n 键与逗号分隔参数 | 可读原因可追溯 |
| `totals` | `items` / `selected` / `size_bytes` | 整数 | 全局合计，必须等于各 `application` 小计之和（AC-08-2） |

- 示例中的 `application/@id` 与 `item/@id` 为**完整 UUID v4**（`AppId` / `CleanupId`，RFC 4122 小写 `8-4-4-4-12`，规则见 §2.1、§3.1），不使用 `app-uuid` 之类占位写法；`application/@id` 与 `InstalledApp.id` 一致，`item/@id` 与 `CleanupItem.id` 一致。
- 导出条目集合与 `wizard-review-tree` 一致（含 `selected` 状态，导出时刻快照）。
- 不导出 `uninstall_command` / `quiet_uninstall_command`（结构中不存在该字段）。
- `resolved = false` 的追踪项（partial path）按 **D7** 处理：**进入清理清单**（`origin = traced`、`selected = false`、`locked = false`、`risk >= caution`），因此出现在 `item` 中并计入 `totals.items`（不计入 `totals.selected`）；界面在 `wizard-review-tree` 中标注「路径不完整」并默认不勾选，用户显式勾选后按确认阶梯（等级 2/3）执行；未勾选则不删除（`docs/ARCHITECTURE.md` §9.4、`docs/UI-UX-SPEC.md` §5.2）。其数量同时在追踪面板单列展示（`TraceSession.degraded` 相关提示）。

### 4.3 CSV（可选，`ExportFormat::Csv`，与 HTML 同数据源）

列定义（首行为表头，UTF-8 **带 BOM** 以便 Excel 正确识别中文，RFC 4180 转义）：

```text
group,name,version,publisher,size_bytes,size_is_estimated,install_date_utc,source,traced,recent_install
```

启动项 CSV（`ExportModule::StartupList`）：

```text
name,publisher,command,source,scope,enabled
```

规则：字段包含逗号/引号/换行时用 `"` 包裹并将内部 `"` 双写；`command` 字段同样经过 §4.4 脱敏。

### 4.4 脱敏与转义规则（NFR-04、R-12）

| 场景 | 规则 |
| --- | --- |
| HTML 转义 | `&`→`&amp;`、`<`→`&lt;`、`>`→`&gt;`、`"`→`&quot;`、`'`→`&#39;`；禁止把用户数据拼入 `<style>` 或任何属性名位置 |
| XML 转义 | 同上五项，另加：剔除 XML 1.0 非法控制字符（`0x00~0x08`、`0x0B`、`0x0C`、`0x0E~0x1F`）；不写 DTD（防实体注入） |
| CSV 转义 | 见 §4.3；禁止以 `=`、`+`、`-`、`@` 开头的单元格（防公式注入，前插 `'`） |
| 卸载命令 | 永不进入 HTML/CSV/XML（结构上不存在该字段）；日志仅记 `command_sanitized` |
| 命令行参数脱敏（日志/`command_sanitized`） | 参数名不区分大小写匹配 `password`、`passwd`、`pwd`、`token`、`secret`、`key`、`license`、`licence`、`serial`、`activation`、`/p:`、`/pass` 时，其值替换为 `***`；`/install_log` 路径保留但用户名替换为 `%USER%` |
| 用户名与路径 | 日志与导出中的用户目录 `C:\Users\<name>` 替换为 `C:\Users\%USER%`；`%APPDATA%` 等已知路径可缩写但不丢失可读性 |
| 追迹与日志中的注册表值 | 注册表值数据不写入日志正文（仅记录键路径 + 值名），避免误记令牌；`.reg` 备份文件本身包含值，属用户有意产生的备份，需在 UI 提示"备份含完整注册表内容" |
| 应用内提示 | 保存日志与导出前提示"文件包含本机软件清单信息"（R-12 缓解措施 4） |

---

## 5. 删除顺序与呈现顺序

### 5.1 执行阶段固定顺序（ADR-009；`CleanupPlan.stages`）

| 阶段 | 内容 | 约束 |
| --- | --- | --- |
| S1 `Unpin` | 取消开始菜单/任务栏固定（`IStartMenuPinnedList` + 快捷方式兜底） | **必须在文件删除之前**（AC-06-3）；失败仅 Warn |
| S2 `Service` | 停止并删除服务/驱动；先记录 `ServiceSnapshot` | 运行中服务停止失败 → 记 `deferred`，服务删除返回需重启 → 进延迟队列 |
| S3 `RegBackup` | 对将删除的每个键导出 `.reg` | 备份失败 → **中止该键的删除**并记 Failure（FR-05 异常分支） |
| S4 `RegDelete` | 删除注册表键/值（`RegDeleteTreeW` 按最深层优先） | 访问拒绝 → 尝试延迟删除（键级仅登记，不依赖原生机制） |
| S5 `FileDelete` | 删除文件/目录（**深度优先、子项先于父项**） | 重解析点仅删链接本身；占用/拒绝 → 进入 S6 |
| S6 `Pending` | 登记延迟删除（文件调用 `MoveFileExW`；目录仅入自有队列） | 写队列后 `reboot_required = true` |

阶段内按 `CleanupItem.kind`、再按 `path_or_key` 字典序排序，保证确定性（便于测试与日志复现）。

### 5.2 复核树呈现顺序（`wizard-review-tree`）

1. 顶层分组顺序：`File System (N items)` → `Registry (N items)` → `Services & Drivers` → `COM & Shell Extensions` → `File Associations` → `Shortcuts` → `Scheduled Tasks`（后五组仅强制卸载或命中时出现）。
2. 组内排序：`origin`（`traced` 在前）→ `risk`（`safe` → `caution` → `critical`）→ `path_or_key` 升序。
3. 汇总显示：每组的条目数与 `size_bytes` 合计（未知大小不参与合计并显示"部分未知"）。
4. 虚拟滚动：层级深度上限 3（分组 → 子分组 kind → 条目）。

---

## 6. 存储 schema

数据根：安装模式 `%LOCALAPPDATA%\rust-uninstaller\`（`config.json` 在 `%APPDATA%\rust-uninstaller\`）；便携模式 `<exe_dir>\data\`。以下均为相对数据根的路径。

```text
config.json               # AppConfig（JSON，UTF-8 无 BOM，缩进 2 空格；便携模式在 data\config.json）
cache.db                  # SQLite（WAL 模式，另有 cache.db-wal / cache.db-shm）
icons\<cache_key>.png     # 图标缓存（32px / 48px 两档，文件名含尺寸后缀）
logs\session-<ts>.log     # 运行日志（结构化文本，UTF-8）
logs\crash-<ts>.log       # 崩溃日志
trace\<session_id>.jsonl  # 追踪明细（JSONL，追加写）
backups\<session_id>\<seq>-<hash>.reg
quarantine\<session_id>\<相对路径>（可选，默认关闭；`<相对路径>` 为原路径去掉盘符后的相对层级）
exports\                  # 默认导出目录（用户可在 export-dialog 改）
```

### 6.1 SQLite DDL（`PRAGMA user_version = 1`）

```sql
-- 连接级设置（打开后立即执行）
-- PRAGMA journal_mode = WAL;        -- 随后读取实际返回值；非 wal（FAT32/exFAT/SMB）则回退 DELETE 并记 Info（见 ARCHITECTURE §9.6）
-- PRAGMA synchronous = NORMAL;  PRAGMA foreign_keys = ON;
-- PRAGMA busy_timeout = 5000;       -- GUI 与 SYSTEM 重启兜底任务可能并发打开同一库：等待而非立即 SQLITE_BUSY
-- 写入一律置于事务内；缓存表按主键 UPSERT：INSERT INTO apps_cache(...) VALUES(...) ON CONFLICT(id) DO UPDATE SET ...
--   （避免 DELETE+INSERT 的读空窗；payload_json / source_fingerprint / scanned_at 一并更新）
-- 其他状态表用 INSERT OR REPLACE 保证幂等重入

CREATE TABLE IF NOT EXISTS apps_cache (
  id                TEXT PRIMARY KEY,        -- InstalledApp.id（由 DedupKey 派生，稳定）
  grp               TEXT NOT NULL,           -- app_group 枚举名（apps/system/hidden/store）
  display_name      TEXT NOT NULL,
  display_name_norm TEXT NOT NULL,
  publisher_norm    TEXT,
  display_version   TEXT,
  size_bytes        INTEGER,                 -- NULL = 未知
  size_is_estimated INTEGER NOT NULL DEFAULT 0,
  install_date      INTEGER,                 -- UTC Unix 秒
  install_location  TEXT,
  traced            INTEGER NOT NULL DEFAULT 0,
  recent_install    INTEGER NOT NULL DEFAULT 0,
  system_component  INTEGER NOT NULL DEFAULT 0,
  hidden            INTEGER NOT NULL DEFAULT 0,
  limited_access    INTEGER NOT NULL DEFAULT 0,
  icon_cache_key    TEXT,
  scanned_at        INTEGER NOT NULL,
  source_fingerprint TEXT NOT NULL,          -- 来源指纹：扫描结果可复用性判据（组成见 §6.5）；变化即全量重扫（§7）
  payload_json      TEXT NOT NULL            -- 序列化后的完整 InstalledApp（其余字段的唯一来源）
);
CREATE INDEX IF NOT EXISTS idx_apps_group        ON apps_cache(grp, display_name_norm);
CREATE INDEX IF NOT EXISTS idx_apps_traced       ON apps_cache(traced) WHERE traced = 1;
CREATE INDEX IF NOT EXISTS idx_apps_scanned      ON apps_cache(scanned_at);
CREATE INDEX IF NOT EXISTS idx_apps_source_fp    ON apps_cache(source_fingerprint);

CREATE TABLE IF NOT EXISTS startup_cache (
  id             TEXT PRIMARY KEY,
  name           TEXT NOT NULL,
  publisher      TEXT,
  command        TEXT NOT NULL,
  src            TEXT NOT NULL,              -- startup_source 枚举名
  source_key     TEXT NOT NULL,
  scope          TEXT NOT NULL,              -- current_user / all_users / system
  enabled        INTEGER NOT NULL,
  enabled_mech   TEXT NOT NULL,              -- startupapproved / scheduledtaskflag / toolmanaged / alwaysenabled
  managed_by_tool INTEGER NOT NULL DEFAULT 0,
  limited_access INTEGER NOT NULL DEFAULT 0,
  icon_cache_key TEXT,
  scanned_at     INTEGER NOT NULL,
  source_fingerprint TEXT NOT NULL,          -- 来源指纹（与 apps_cache 同一算法，输入含启动项三来源）
  payload_json   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_startup_src   ON startup_cache(src, source_key);
CREATE INDEX IF NOT EXISTS idx_startup_name  ON startup_cache(name);

CREATE TABLE IF NOT EXISTS trace_sessions (
  session_id      TEXT PRIMARY KEY,
  app_id          TEXT,                      -- 关联的 InstalledApp.id（可空）
  app_name_hint   TEXT,
  setup_path      TEXT,
  provider        TEXT NOT NULL,              -- etw_modern / etw_nt_kernel_logger / minifilter
  degraded        INTEGER NOT NULL DEFAULT 0,
  degradations    TEXT,                       -- JSON 数组
  started_at      INTEGER NOT NULL,
  ended_at        INTEGER,
  record_count    INTEGER NOT NULL DEFAULT 0,
  appended_to     TEXT,                       -- 追加模式父会话 ID
  status          TEXT NOT NULL,              -- running / closed / aborted
  payload_json    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_trace_sessions_app ON trace_sessions(app_id);

CREATE TABLE IF NOT EXISTS trace_records (
  session_id   TEXT NOT NULL REFERENCES trace_sessions(session_id) ON DELETE CASCADE,
  seq          INTEGER NOT NULL,
  record_id    TEXT NOT NULL,
  ts           INTEGER NOT NULL,
  ts_ms        INTEGER NOT NULL DEFAULT 0,
  op           TEXT NOT NULL,                -- create / write / rename / delete
  target       TEXT NOT NULL,                -- file / directory / registrykey / registryvalue
  path         TEXT NOT NULL,
  value_name   TEXT,
  old_path     TEXT,
  pid          INTEGER NOT NULL,
  parent_id    TEXT,
  role         TEXT NOT NULL,
  resolved     INTEGER NOT NULL DEFAULT 1,
  PRIMARY KEY (session_id, seq)
);
CREATE INDEX IF NOT EXISTS idx_trace_records_path ON trace_records(session_id, path);
CREATE INDEX IF NOT EXISTS idx_trace_records_pid  ON trace_records(session_id, pid);

CREATE TABLE IF NOT EXISTS uninstall_sessions (
  session_id      TEXT PRIMARY KEY,
  kind            TEXT NOT NULL,             -- uninstall / force_removal / batch_*
  state           TEXT NOT NULL,             -- uninstall_state 枚举名
  started_at      INTEGER NOT NULL,
  ended_at        INTEGER,
  reboot_required INTEGER NOT NULL DEFAULT 0,
  elevated        INTEGER NOT NULL DEFAULT 0,
  portable_mode   INTEGER NOT NULL DEFAULT 0,
  counts_json     TEXT NOT NULL,             -- SessionCounts
  targets_json    TEXT NOT NULL,             -- 目标应用 ID/名称
  payload_json    TEXT NOT NULL              -- 完整 UninstallSession（含 items 快照）
);
CREATE INDEX IF NOT EXISTS idx_sessions_state ON uninstall_sessions(state, started_at);

CREATE TABLE IF NOT EXISTS uninstall_log_entries (
  session_id   TEXT NOT NULL,
  seq          INTEGER NOT NULL,
  ts           INTEGER NOT NULL,
  ts_ms        INTEGER NOT NULL DEFAULT 0,
  op           TEXT NOT NULL,
  target       TEXT NOT NULL,
  result       TEXT NOT NULL,                -- attempt / success / failure / skipped / info / warn
  error_code   TEXT,
  error_kind   TEXT,
  message_key  TEXT NOT NULL,
  message_args TEXT,                         -- JSON 数组
  explanation  TEXT,
  attempt      INTEGER NOT NULL DEFAULT 1,
  elapsed_ms   INTEGER,
  PRIMARY KEY (session_id, seq)
);
CREATE INDEX IF NOT EXISTS idx_log_entries_ts     ON uninstall_log_entries(ts);
CREATE INDEX IF NOT EXISTS idx_log_entries_result ON uninstall_log_entries(session_id, result);

CREATE TABLE IF NOT EXISTS pending_deletes (
  id               TEXT PRIMARY KEY,
  session_id       TEXT,
  kind             TEXT NOT NULL,            -- file / directory / registrykey / service
  path_or_key      TEXT NOT NULL,
  depth            INTEGER NOT NULL DEFAULT 0,
  native_registered INTEGER NOT NULL DEFAULT 0,
  state            TEXT NOT NULL,            -- queued / retried / done / failed / expired
  attempts         INTEGER NOT NULL DEFAULT 0,
  last_error       TEXT,
  error_kind       TEXT,
  first_failed_at  INTEGER NOT NULL,
  completed_at     INTEGER,
  note             TEXT
);
CREATE INDEX IF NOT EXISTS idx_pending_state ON pending_deletes(state, depth DESC);

CREATE TABLE IF NOT EXISTS settings (
  key        TEXT PRIMARY KEY,               -- 目前仅：schema_version / machine_fingerprint / last_scan_summary 等
  value      TEXT NOT NULL,
  updated_at INTEGER NOT NULL
);
```

**版本化与迁移（`config/migrate.rs` 与 `DbActor::migrate`）**

| 版本 | 内容 | 迁移方式 |
| --- | --- | --- |
| 1 | 上述全部表与索引（M1 建立基线） | 逐条执行 §6.1 的 `CREATE TABLE IF NOT EXISTS <表名> (<列定义>)` 与 `CREATE INDEX IF NOT EXISTS <索引名> ON <表名> (<列>)`，幂等；全部执行成功后写入 `PRAGMA user_version = 1` |
| 后续 | 每次结构变更必须同时提供 `up: &str`（`ALTER TABLE`）与规则「只加列不删列，列不可为空时给默认值」 | 启动时读 `user_version` → 在单个事务内顺序执行 `up` 脚本 → 更新 `user_version`；失败则回滚并降级为只读模式（提示导出日志） |
| 版本过新 | 若 `user_version > 当前支持版本`，拒绝写入并提示"数据文件来自更新版本"，以只读方式打开 | 防止降级破坏数据 |

**不存表但需注意的数据**：`config.json` 中的 `schema_version` 与 SQLite `user_version` 独立维护；`AppConfig` 迁移失败时备份原文件并落默认值（PRD FR-09 异常分支）。

### 6.2 `config.json` 示例（默认值）

```json
{
  "schema_version": 1,
  "language": "zh-CN",
  "theme": "system",
  "toolbar_position": "top",
  "show_secondary_toolbar": true,
  "sorting": { "field": "name", "direction": "ascending" },
  "columns": { "name_px": 320.0, "size_px": 110.0, "installed_px": 130.0, "traced_px": 72.0 },
  "window": { "width": 1180.0, "height": 720.0, "maximized": false, "detail_panel_px": 300.0 },
  "timeouts": { "uninstaller_secs": 600, "trace_secs": 1800, "size_estimate_ms": 2000 },
  "logging": { "level": "info", "retention_sessions": 10 },
  "cleanup": { "quarantine_files": false, "backup_registry": true, "confirm_critical_typing": true },
  "exclusions": { "paths": [], "publishers": [], "key_patterns": [] },
  "scan": { "recent_install_days": 30, "include_store": true, "size_depth_limit": 8, "size_entry_limit": 50000 },
  "ui": { "row_height": 40.0, "show_estimated_marker": true, "confirm_on_exit": false },
  "network": { "browser_jumps_enabled": true },
  "tracing": { "enabled": true, "prefer_driver_enhancement": false, "keep_sessions": 20 },
  "telemetry": { "enabled": false },
  "auto": { "single_instance": true }
}
```

> 说明：字段顺序与 §2.9 的 `AppConfig` 定义顺序一致。排序状态只在 `sorting` 维护（`columns` 仅存像素宽度），避免单一事实被两处字段争夺；`columns` 在 UI 规范中对应 `sort-header` 的列宽。

### 6.3 追踪 JSONL（`trace\<session_id>.jsonl`，每行一条 `TraceRecord`）

```jsonl
{"record_id":"0f0c3a9e-1a2b-4c3d-8e9f-0a1b2c3d4e5f","session_id":"7b2f1c90-4a5b-4c6d-9e7f-0a1b2c3d4e5f","seq":1,"ts":1767225599,"ts_ms":120,"op":"create","target":"file","path":"C:\\Program Files\\Example\\app.exe","value_name":null,"old_path":null,"pid":5124,"tid":5128,"process_name":"setup.exe","parent_id":null,"role":"root_installer","resolved":true,"resolved_partial":false}
{"record_id":"1a2b3c4d-5e6f-4a7b-8c9d-0e1f2a3b4c5d","session_id":"7b2f1c90-4a5b-4c6d-9e7f-0a1b2c3d4e5f","seq":2,"ts":1767225600,"ts_ms":15,"op":"write","target":"registrykey","path":"HKLM\\SOFTWARE\\Example\\Settings","value_name":"InstallPath","old_path":null,"pid":5124,"tid":5128,"process_name":"setup.exe","parent_id":null,"role":"root_installer","resolved":true,"resolved_partial":false}
```

- 一行一条、UTF-8、`\n` 换行（不使用 `\r\n`）；`path` 中的反斜杠必须 JSON 转义。
- 示例中的 `session_id` 与 `record_id` 均为**完整合法值**（UUID v4 小写 8-4-4-4-12；本文件所有 JSON/JSONL 示例均不省略字段值，无 `...` 之类省略占位），`session_id` 与 §6.3 目录名、§8.7 `TraceSession.session_id` 保持一致。
- 追加写；崩溃后以「最后一行不完整则丢弃该行」容错（`session.status = aborted`）。
- SQLite `trace_records` 为可查询副本（批量事务写入），JSONL 为权威原始流（用于重建）。

### 6.4 HTML 报告字段清单（与 §4.1 对应）

`title`、`meta{generated_at, app_version, build, locale, os_name, os_version, os_arch, elevated, portable_mode, total_items, total_size}`、`table[ app_export_row ]`、`footer`。实现要求：`<meta charset="utf-8">`、`<meta name="viewport">`、内联 CSS 变量同时定义明/暗（`@media (prefers-color-scheme: dark)`）。

### 6.5 数据字典：SQLite 列 ↔ Rust 字段对照

| 表.列 | Rust 字段 | 备注 |
| --- | --- | --- |
| `apps_cache.id` | `InstalledApp.id` | 主键，稳定 ID |
| `apps_cache.payload_json` | `InstalledApp`（完整序列化） | 其余列仅为索引/查询副本，冲突时以 `payload_json` 为准 |
| `apps_cache.source_fingerprint` | 无直接 Rust 字段（`ScanService` 计算后写入） | **来源指纹**：`sha256` 取前 16 位十六进制；输入 = OS build 号 + 三注册表视图（64/32 位 + HKCU）键集合 + MSI 产品数 + Store 包数；与 `scanned_at` 共同决定缓存失效（§7） |
| `startup_cache.source_fingerprint` | 无直接 Rust 字段（`StartupService` 计算后写入） | 同一算法，输入 = OS build 号 + Run 键值集合 + 启动文件夹条目集合 + 任务计划条目数 |
| `startup_cache.enabled_mech` | `StartupEntry.enabled_mechanism` | 与 Win8+ 任务管理器一致 |
| `trace_records.seq` | `TraceRecord.seq` | 与 `(session_id, seq)` 主键一致 |
| `uninstall_log_entries.seq` | `UninstallLogEntry.seq` | 同一会话严格递增 |
| `pending_deletes.depth` | `PendingDeleteEntry.depth` | 索引排序 `depth DESC` 保证深路径优先 |
| `settings.key = schema_version` | — | 与 `PRAGMA user_version` 同步维护（互为校验） |

---

## 7. 数据生命周期与清理策略

| 数据 | 默认保留 | 清空条件 | 依据 |
| --- | --- | --- | --- |
| `apps_cache` | 直到下次扫描覆盖 | 启动时 `source_fingerprint` 变化或 `scanned_at` 超过 7 天 → 全量重扫并替换；F5 立即重扫 | NFR-01（冷启动 ≤2s，需缓存） |
| `startup_cache` | 直到下次扫描 | 同上 | FR-11 |
| `icons\*.png` | 最近 30 天未引用即回收 | 扫描结束时按 `icon_cache_key` 集合做标记清除；总容量上限 50MB（LRU 淘汰） | NFR-01、A-01 |
| `trace\<id>.jsonl` + `trace_records` | 最近 `tracing.keep_sessions`（默认 20）个会话 | 超出按 `started_at` 升序删除（含级联删除 records） | FR-10 |
| `uninstall_sessions` / `uninstall_log_entries` | 最近 50 个会话 | 超出删除（保留最近 10 个含失败的会话） | NFR-07 |
| `logs\session-*.log` | 最近 `logging.retention_sessions`（默认 10）个会话文件 | 超出按时间删除 | NFR-07、PRD NFR-07「保留最近 10 次会话」 |
| `logs\crash-*.log` | 最近 10 个 | 同上 | NFR-07 |
| `backups\<session>\*.reg` | 最近 10 个会话目录 | 超出删除；文件可被用户手工删除，不在 UI 强制管理 | ADR-008、R-12 |
| `quarantine\<session>\` | 7 天 | 到期自动删除（**删除前记 Info 日志**）；默认功能关闭 | PRD FR-05（可选） |
| `pending_deletes`（`state=done`） | 30 天 | 到期删除；`failed` 保留直到用户处理或 90 天（并在 UI 提示手动处理） | AC-05-4、R-04 |
| `exports\` | 由用户管理 | 程序不自动删除用户导出目录中的文件 | R-12 |
| `config.json` 损坏副本 | 保留最近 3 份 `config.corrupt.<ts>.json` | 超出删除 | NFR-07 |

**执行时机**：上述回收在应用启动后 60 秒的空闲窗口（由 `DbActor` 串行执行）与每次扫描结束时执行，失败只记 Warn，不阻断主流程。

**隐私边界**：所有数据仅存本机数据根；无任何上传路径（NFR-08）；日志脱敏在写盘前完成（§4.4）。

---

## 8. 示例数据（字段与类型、枚举序列化名一致）

> 时间戳换算：`1798588800` = 2026-12-30T00:00:00Z（文档基线日）；`1796083200` = 2026-12-01T00:00:00Z。

### 8.1 `InstalledApp`（Apps 分组，含双来源）

```json
{
  "id": "5b2c8f14-0a3d-4e2b-9c57-1f0d2a6b7c88",
  "group": "apps",
  "display_name": "Example Studio 2026",
  "display_name_norm": "example studio 2026",
  "display_version": "1.2.3",
  "publisher": "Example Corp",
  "publisher_norm": "example corp",
  "install_date": 1796083200,
  "update_date": 1796083200,
  "size_bytes": 268435456,
  "size_is_estimated": false,
  "size_unavailable_reason": null,
  "install_location": "C:\\Program Files\\Example Studio",
  "uninstall_command": "\"C:\\Program Files\\Example Studio\\unins000.exe\" /SILENT",
  "quiet_uninstall_command": "\"C:\\Program Files\\Example Studio\\unins000.exe\" /VERYSILENT",
  "uninstall_command_sanitized": "\"C:\\Program Files\\Example Studio\\unins000.exe\" /SILENT",
  "modify_command": null,
  "product_code": null,
  "icon_cache_key": "sha256:3f9a1c2b7d4e5f60:32",
  "has_icon": true,
  "system_component": false,
  "no_remove": false,
  "no_modify": false,
  "hidden": false,
  "traced": true,
  "recent_install": true,
  "forced_only": false,
  "limited_access": false,
  "registry_key_path": "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ExampleStudio2026_is1",
  "install_location_exists": true,
  "homepage_url": "https://example.com/studio",
  "help_url": null,
  "sources": [
    { "kind": "registry_uninstall_64", "source_key": "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ExampleStudio2026_is1", "limited_access": false },
    { "kind": "registry_uninstall_32", "source_key": "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ExampleStudio2026_is1", "limited_access": false }
  ],
  "source_keys": [
    "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ExampleStudio2026_is1",
    "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ExampleStudio2026_is1"
  ],
  "is_appx": false,
  "architecture": "x64",
  "scanned_at": 1798588800
}
```

### 8.2 `InstalledApp`（Store 分组，大小不可用）

```json
{
  "id": "a7c1d2e3-5f6a-4b7c-8d9e-0f1a2b3c4d5e",
  "group": "store",
  "display_name": "Contoso Notes",
  "display_name_norm": "contoso notes",
  "display_version": "4.1.0.0",
  "publisher": "CN=Contoso",
  "publisher_norm": "cn=contoso",
  "install_date": null,
  "update_date": 1796083200,
  "size_bytes": null,
  "size_is_estimated": false,
  "size_unavailable_reason": "access_denied",
  "install_location": "C:\\Program Files\\WindowsApps\\ContosoNotes_4.1.0.0_x64__8wekyb3d8bbwe",
  "uninstall_command": null,
  "quiet_uninstall_command": null,
  "uninstall_command_sanitized": "PackageManager.RemovePackageAsync",
  "modify_command": null,
  "product_code": "ContosoNotes_8wekyb3d8bbwe",
  "icon_cache_key": null,
  "has_icon": false,
  "system_component": false,
  "no_remove": false,
  "no_modify": false,
  "hidden": false,
  "traced": false,
  "recent_install": false,
  "forced_only": false,
  "limited_access": true,
  "registry_key_path": null,
  "install_location_exists": true,
  "homepage_url": null,
  "help_url": null,
  "sources": [ { "kind": "appx_package", "source_key": "ContosoNotes_4.1.0.0_x64__8wekyb3d8bbwe", "limited_access": true } ],
  "source_keys": [ "ContosoNotes_4.1.0.0_x64__8wekyb3d8bbwe" ],
  "is_appx": true,
  "architecture": "x64",
  "scanned_at": 1798588800
}
```

### 8.3 `StartupEntry`

```json
{
  "id": "c4e5f6a7-1b2c-4d3e-9f8a-7b6c5d4e3f21",
  "name": "ExampleUpdater",
  "publisher": "Example Corp",
  "command": "\"C:\\Program Files\\Example Studio\\updater.exe\" /tray",
  "command_parsed": { "exe": "C:\\Program Files\\Example Studio\\updater.exe", "args": ["/tray"], "resolved_exe_exists": true },
  "source": "scheduled_task",
  "source_key": "\\Example\\ExampleUpdater",
  "scope": "all_users",
  "enabled": false,
  "enabled_mechanism": "scheduled_task_flag",
  "trigger": "At log on",
  "icon_cache_key": "sha256:3f9a1c2b7d4e5f60:32",
  "limited_access": false,
  "managed_by_tool": false,
  "raw_value_kind": null,
  "unsigned_or_suspicious": false
}
```

### 8.4 `CleanupItem`（safe，追踪来源，已删除）

```json
{
  "id": "d9f0a1b2-3c4d-4e5f-8a6b-7c8d9e0f1a2b",
  "kind": "directory",
  "path_or_key": "C:\\Program Files\\Example Studio\\cache",
  "value_name": null,
  "origin": "traced",
  "rule_id": "risk.traced-exact",
  "reason": "cleanup.reason.traced_create",
  "reason_args": ["TraceSession 7b2f1c90-4a5b-4c6d-9e7f-0a1b2c3d4e5f"],
  "risk": "safe",
  "locked": false,
  "selected": true,
  "owner_app_id": "5b2c8f14-0a3d-4e2b-9c57-1f0d2a6b7c88",
  "owner_app_name": "Example Studio 2026",
  "trace_session_id": "7b2f1c90-4a5b-4c6d-9e7f-0a1b2c3d4e5f",
  "size_bytes": 1048576,
  "exists_at_scan": true,
  "backup_ref": null,
  "error_code": null,
  "error_kind": null,
  "result": "done",
  "service_original_state": null,
  "duplicate_of": null
}
```

### 8.5 `CleanupItem`（critical + locked，命中受保护路径）

```json
{
  "id": "e1f2a3b4-5c6d-4e7f-9a8b-0c1d2e3f4a5b",
  "kind": "file",
  "path_or_key": "C:\\Windows\\System32\\example_vcruntime.dll",
  "value_name": null,
  "origin": "heuristic",
  "rule_id": "risk.protected-hit",
  "reason": "cleanup.reason.protected_path",
  "reason_args": ["%WINDIR%"],
  "risk": "critical",
  "locked": true,
  "selected": false,
  "owner_app_id": "5b2c8f14-0a3d-4e2b-9c57-1f0d2a6b7c88",
  "owner_app_name": "Example Studio 2026",
  "trace_session_id": null,
  "size_bytes": 245760,
  "exists_at_scan": true,
  "backup_ref": null,
  "error_code": null,
  "error_kind": null,
  "result": "skipped_by_user",
  "service_original_state": null,
  "duplicate_of": null
}
```

### 8.6 `CleanupItem`（Service，critical，含原状态）

```json
{
  "id": "f2a3b4c5-6d7e-4f8a-9b0c-1d2e3f4a5b6c",
  "kind": "service",
  "path_or_key": "ExampleUpdaterSvc",
  "value_name": null,
  "origin": "heuristic",
  "rule_id": "risk.system-tier",
  "reason": "cleanup.reason.service_from_install_dir",
  "reason_args": ["ExampleUpdaterSvc"],
  "risk": "critical",
  "locked": false,
  "selected": false,
  "owner_app_id": "5b2c8f14-0a3d-4e2b-9c57-1f0d2a6b7c88",
  "owner_app_name": "Example Studio 2026",
  "trace_session_id": null,
  "size_bytes": null,
  "exists_at_scan": true,
  "backup_ref": null,
  "error_code": null,
  "error_kind": null,
  "result": "pending",
  "service_original_state": {
    "service_name": "ExampleUpdaterSvc",
    "display_name": "Example Studio Update Service",
    "start_type": "auto",
    "state": "running",
    "image_path": "C:\\Program Files\\Example Studio\\updater.exe -service",
    "is_driver": false,
    "dependents": []
  },
  "duplicate_of": null
}
```

### 8.7 `TraceSession`

```json
{
  "session_id": "7b2f1c90-4a5b-4c6d-9e7f-0a1b2c3d4e5f",
  "app_id": "5b2c8f14-0a3d-4e2b-9c57-1f0d2a6b7c88",
  "app_name_hint": "Example Studio 2026",
  "setup_path": "D:\\installers\\ExampleStudio2026.exe",
  "setup_args": ["/QUIET", "TOKEN=***"],
  "install_log_ref": "logs\\install-20261230.log",
  "started_at": 1798588800,
  "ended_at": 1798589040,
  "root_pid": 5124,
  "root_pid_created_at": 1798588798,
  "provider": "etw_modern",
  "degraded": false,
  "degradations": [],
  "record_count": 2,
  "nested_children": [5200],
  "appended_to": null,
  "status": "closed"
}
```

### 8.8 `UninstallSession` + `UninstallLogEntry`（节选）

```json
{
  "session_id": "3a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d",
  "kind": "uninstall",
  "target_app_ids": ["5b2c8f14-0a3d-4e2b-9c57-1f0d2a6b7c88"],
  "target_app_names": ["Example Studio 2026"],
  "state": "reboot_pending",
  "started_at": 1798588800,
  "ended_at": 1798589400,
  "trace_session_ids": ["7b2f1c90-4a5b-4c6d-9e7f-0a1b2c3d4e5f"],
  "items": [],
  "uninstaller_run": {
    "command_kind": "standard",
    "command_sanitized": "\"C:\\Program Files\\Example Studio\\unins000.exe\" /SILENT",
    "started_at": 1798588810,
    "ended_at": 1798589100,
    "exit_code": 0,
    "timed_out": false,
    "terminated_by_user": false,
    "job_terminated": false,
    "timeout_secs": 600
  },
  "counts": { "total": 12, "safe": 8, "caution": 3, "critical": 1, "done": 11, "failed": 1, "skipped": 0, "deferred": 1 },
  "reboot_required": true,
  "log_ref": "logs\\session-1798588800.log",
  "exported_xml_ref": "exports\\cleanup-20261230-120000.xml",
  "terminated_processes": [ { "pid": 7412, "name": "updater.exe", "image_path": "C:\\Program Files\\Example Studio\\updater.exe", "terminated": true } ],
  "elevated": true,
  "portable_mode": false
}
```

```json
{
  "seq": 47,
  "ts": 1798589350,
  "ts_ms": 512,
  "session_id": "3a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d",
  "op": "file_delete",
  "target": "C:\\Program Files\\Example Studio\\cache\\index.dat",
  "target_kind": "file",
  "result": "failure",
  "error_code": "0x80070020",
  "error_kind": "sharing_violation",
  "message_key": "log.file_delete.in_use",
  "message_args": ["index.dat", "7412"],
  "explanation": "文件被 updater.exe (PID 7412) 占用，已排入重启后删除队列",
  "attempt": 1,
  "elapsed_ms": 12
}
```

### 8.9 `PendingDeleteEntry`

```json
{
  "id": "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4e",
  "session_id": "3a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d",
  "kind": "file",
  "path_or_key": "\\\\?\\C:\\Program Files\\Example Studio\\cache\\index.dat",
  "depth": 3,
  "native_registered": true,
  "state": "queued",
  "attempts": 1,
  "last_error": "0x80070020",
  "error_kind": "sharing_violation",
  "first_failed_at": 1798589350,
  "completed_at": null,
  "note": "in-use by PID 7412 (updater.exe)"
}
```

### 8.10 `BatchJob`

```json
{
  "job_id": "b1c2d3e4-5f6a-4b7c-8d9e-0f1a2b3c4d5e",
  "kind": "batch_force_removal",
  "targets": [
    { "app_id": "5b2c8f14-0a3d-4e2b-9c57-1f0d2a6b7c88", "name": "Example Studio 2026", "group": "apps", "forced_only": false },
    { "app_id": "a7c1d2e3-5f6a-4b7c-8d9e-0f1a2b3c4d5e", "name": "Contoso Notes", "group": "store", "forced_only": false }
  ],
  "merged_plan": [],
  "state": "running",
  "current_index": 1,
  "results": [
    { "app_id": "5b2c8f14-0a3d-4e2b-9c57-1f0d2a6b7c88", "name": "Example Studio 2026", "outcome": "partial", "session_id": "3a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d", "error_code": "0x80070020", "note": "1 项需重启后完成" }
  ],
  "counts": { "total": 17, "safe": 12, "caution": 4, "critical": 1, "done": 15, "failed": 1, "skipped": 0, "deferred": 1 },
  "started_at": 1798588800,
  "ended_at": null,
  "concurrency": 1
}
```

### 8.11 `ExportPayload`（`ExportFormat::Csv` + `ExportModule::AppList`，即 `format=csv`、`module=app_list` 的示例）

> 说明：`module` 取值见 §2.11 `ExportModule`（序列化为 `app_list` / `startup_list` / `cleanup_review` / `log`）。本示例为应用列表导出，故 `apps` 非空、`startups`/`cleanup` 为空，CSV 列头取 §4.3 的 `app_list` 定义；导出清理复核清单时 `module` 为 `cleanup_review`，行结构取自 §2.11 的 `CleanupExportRow`（`kind, path_or_key, value_name, origin, risk, selected, locked, rule_id, owner_app_name, size_bytes`），§4.3 仅对 `app_list` 与 `startup_list` 给出固定列头。

```json
{
  "format": "csv",
  "module": "app_list",
  "generated_at": 1798588800,
  "app_version": "0.1.0",
  "build": "2612301639",
  "locale": "zh-CN",
  "machine": { "os_name": "Windows 11", "os_version": "10.0.26100", "os_arch": "x86_64", "is_elevated": true, "portable_mode": false },
  "apps": [
    { "name": "Example Studio 2026", "version": "1.2.3", "publisher": "Example Corp", "size_bytes": 268435456, "size_is_estimated": false, "install_date": 1796083200, "group": "apps", "source": "registry_uninstall_64", "traced": true, "recent_install": true }
  ],
  "startups": [],
  "cleanup": [],
  "summary": { "total": 1, "by_group": [["apps", 1]], "total_size_bytes": 268435456, "estimated_count": 0 }
}
```

对应 CSV 首行（UTF-8 BOM `EF BB BF` 开头）：`group,name,version,publisher,size_bytes,size_is_estimated,install_date_utc,source,traced,recent_install`

```csv
apps,Example Studio 2026,1.2.3,Example Corp,268435456,false,1796083200,registry_uninstall_64,true,true
```

---

## 9. 与其它文档的对应关系

| 本文内容 | 架构依据 | 界面依据 | PRD 依据 |
| --- | --- | --- | --- |
| §2.2 `InstalledApp` | `docs/ARCHITECTURE.md` §6.1、§9.1 | `docs/UI-UX-SPEC.md` §3 `app-list` 列与 `app-detail-panel` 字段 | FR-01、FR-03 |
| §2.3 `DedupKey` | §9.1 | — | FR-01 规则 3（差异见 §3.1 与 ARCHITECTURE §14 F-01） |
| §2.4 `StartupEntry` | §6.5、§9.5 | `startup-list` / `startup-detail-panel` | FR-11 |
| §2.5 `CleanupItem` | §8、§9.2 | `wizard-review-tree`、`risk-badge` | FR-05、FR-06 |
| §2.6 `TraceSession`/`TraceRecord` | §9.4 | `trace-install-dialog` | FR-10 |
| §2.7 `UninstallSession` | §5.4、§9.2 | `uninstall-wizard`、`wizard-progress` | FR-04、FR-07、FR-08 |
| §2.8 `PendingDeleteEntry` | §9.3 | `pending-delete-panel` | FR-05 规则 5、AC-05-4 |
| §2.9 `AppConfig` | §9.6 | `preferences-dialog` | FR-09、FR-12 |
| §2.10 `BatchJob` | §5.5、§9.2 | `batch-action-bar`、`batch-progress` | FR-07 |
| §2.11 `ExportPayload` | §4.2 `src/export/*`（格式与转义见本文 §4）、§12 | `export-dialog`、`log-viewer` | FR-08 |
| §2.2 搜索与排序字段（`display_name_norm`、`publisher_norm`、`install_location`、`source_keys`） | §9.1（归一化与去重） | `search-box`、`filter-bar`、`sort-header`（UI 规范 §11） | FR-02（AC-02-1~AC-02-4） |
| §2.1 `AppSource.limited_access`、§2.2 `InstalledApp.limited_access`、§2.4 `StartupEntry.limited_access` + `enabled_mechanism`、§2.7 `UninstallSession.elevated`、§2.11 `MachineInfo.is_elevated` | §6.6（提权与权限）、§8.3 | `permission-banner`、`startup-elevation-flow`（UI 规范 §4.10）、只读降级态（UI 规范 §5.1） | FR-13（AC-13-1、AC-13-2、AC-13-3） |
| §2.5 `CleanupItem.locked`、§3.4 默认勾选式、§4.2 `partial_path` 条目 | §8.1（风险表与确认阶梯，唯一权威在本文 §3.3/§3.4）、§9.4 | `wizard-review-tree`、`risk-badge`、确认对话框（UI 规范 §5.2） | FR-05 规则 3、AC-05-2（D7：`selected = safe && !locked`） |
| §6.1 `apps_cache` / `startup_cache` 的 `source_fingerprint` 与 UPSERT 写入 | §9.6（SQLite 写入与缓存）、§7.1 约束 4（`DbSink`，core 不依赖 `rusqlite`） | —（内部存储，不经界面暴露） | NFR-01（冷启动 ≤2s）、NFR-07 |


