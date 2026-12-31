# 示例代码与用法示例

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/EXAMPLES.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档版本 | v0.1.0（修订 1） |
| 文档状态 | **规划示例**：仓库已有 M1 首批源码但无可执行产物（B1~B4 待 Windows SDK）；以下示例用于说明目标用法与数据格式，随 M1 起实现逐条验证并回写 |
| 责任人 | 寇豆码（工程师） |
| 读者 | 最终用户、IT 管理员、贡献者、QA |
| 关联文档 | `docs/USER-GUIDE.md`、`docs/CLI-REFERENCE.md`、`docs/PRD.md`、`docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/QA-PLAN.md`、`docs/RISKS.md` |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0（修订 1） | 寇豆码 | 初版：按 `docs/DATA-MODEL.md`、`docs/ARCHITECTURE.md` §15、`docs/QA-PLAN.md` §3/§5 编写配置、便携布局、CLI、管理员场景、数据格式、贡献者命令与安全反例示例 |

---

## 目录

- [0. 阅读须知（状态标签与验证方式）](#0-阅读须知状态标签与验证方式)
- [1. 配置文件示例（`config.json`）](#1-配置文件示例configjson)
- [2. 便携模式目录布局](#2-便携模式目录布局)
- [3. 命令行示例](#3-命令行示例)
- [4. IT 管理员场景示例（PowerShell）](#4-it-管理员场景示例powershell)
- [5. 数据格式示例](#5-数据格式示例)
- [6. 贡献者入门示例（M1 落地后可用）](#6-贡献者入门示例m1-落地后可用)
- [7. 常见错误示例与安全反例](#7-常见错误示例与安全反例)

---

## 0. 阅读须知（状态标签与验证方式）

**当前仓库状态**：M1 首批落码进行中——已有三 crate 工作区与 `crates/uninstaller-core` 首批源码（含 61 个单元测试），**但没有可执行文件**（B1~B4 链接受缺 Windows SDK 阻塞）。因此本文件中**以可执行产物为前提的命令与脚本当前都无法运行**，它们描述的是 M1~M5 落地后的目标形态；仓库内已可执行的门禁命令（`cargo fmt`/`cargo clippy`/`cargo test -p uninstaller-core`）见 §6 与 `docs/STATE.md` §2 第 7 条。

全文统一使用两类状态标签：

| 标签 | 含义 | 何时可使用 |
| --- | --- | --- |
| `【规划示例·M1 后可用】`（或标注具体里程碑，如 `·M4 后可用`） | 目标用法的完整示例，尚未在真实产物上验证 | 对应里程碑交付后；使用前请核对文中「验证依据」章节的最新内容 |
| `【格式示例·当前不可执行】` | 数据格式（JSON / JSONL / XML / CSV）的合法样本，当前可用于测试夹具与评审，但没有程序可以消费它 | 当前即可作夹具/契约对照；不作为「功能已可用」的证据 |

| 示例区 | 依赖里程碑 | 验证依据 |
| --- | --- | --- |
| §1 配置文件 | M1（配置模型落盘） | `docs/DATA-MODEL.md` §2.9、§6.2；`docs/ARCHITECTURE.md` §9.6 |
| §2 便携模式布局 | M1（按便携设计，M5 交付便携包） | `docs/ARCHITECTURE.md` §9.6、§15.4；`docs/PRD.md` FR-12 |
| §3 命令行 | `/install`、`/install_log`、`/uninstall_service`：M4；`/startup`、`/store_apps`：M5 | `docs/PRD.md` FR-14；`docs/ARCHITECTURE.md` §15.5 |
| §4 管理员场景 | 导出 M1（GUI）；追踪 M4；延迟删除回执 M2 | `docs/PRD.md` FR-08/FR-10/FR-05；`docs/ARCHITECTURE.md` §9.3 |
| §5 数据格式 | 当前即可作为契约样本 | `docs/DATA-MODEL.md` §4.2、§4.3、§6.3、§8.8、§8.11 |
| §6 贡献者命令 | M1 起 | `docs/ARCHITECTURE.md` §15.3、§15.4；`docs/QA-PLAN.md` §3.2、§3.3 |

---

## 1. 配置文件示例（`config.json`）

### 1.1 默认配置（与 `docs/DATA-MODEL.md` §6.2 逐字段一致）

`【格式示例·当前不可执行】`（M1 起由 `ConfigService` 读写；JSON，UTF-8 无 BOM，缩进 2 空格）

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

字段清单与默认值来源：`docs/DATA-MODEL.md` §2.9（类型定义）与 §6.2（默认值示例）。**不得增删字段**；字段顺序与 §2.9 的 `AppConfig` 定义顺序一致。

### 1.2 自定义偏好示例（字段集与 1.1 完全相同，仅取值不同）

`【格式示例·当前不可执行】`——演示合法枚举值与用户排除列表；所有枚举值均在 `docs/DATA-MODEL.md` §2.9 的定义范围内

```json
{
  "schema_version": 1,
  "language": "zh-Hant",
  "theme": "dark",
  "toolbar_position": "side",
  "show_secondary_toolbar": false,
  "sorting": { "field": "install_date", "direction": "descending" },
  "columns": { "name_px": 360.0, "size_px": 120.0, "installed_px": 140.0, "traced_px": 72.0 },
  "window": { "width": 1440.0, "height": 900.0, "maximized": true, "detail_panel_px": 320.0 },
  "timeouts": { "uninstaller_secs": 900, "trace_secs": 3600, "size_estimate_ms": 3000 },
  "logging": { "level": "debug", "retention_sessions": 20 },
  "cleanup": { "quarantine_files": true, "backup_registry": true, "confirm_critical_typing": true },
  "exclusions": {
    "paths": ["D:\\Projects\\shared-tools"],
    "publishers": ["Contoso Ltd"],
    "key_patterns": ["*\\Software\\Contoso\\*"]
  },
  "scan": { "recent_install_days": 14, "include_store": true, "size_depth_limit": 6, "size_entry_limit": 20000 },
  "ui": { "row_height": 44.0, "show_estimated_marker": true, "confirm_on_exit": true },
  "network": { "browser_jumps_enabled": false },
  "tracing": { "enabled": true, "prefer_driver_enhancement": false, "keep_sessions": 30 },
  "telemetry": { "enabled": false },
  "auto": { "single_instance": true }
}
```

要点（均有文档依据）：

| 项 | 说明 | 依据 |
| --- | --- | --- |
| `language` 取值 | 只允许 `zh-CN`、`zh-Hant`、`en`；非法值（未知代码、大小写变体、空串）回退 `zh-CN` 并记 Warn、保留 `config.corrupt.<ts>.json` | `docs/DATA-MODEL.md` §2.9 枚举校验规则；`docs/ARCHITECTURE.md` §15.6 规则 4 |
| `sorting.field` 取值 | `name` / `size` / `install_date` / `update_date`；`direction` 为 `ascending` / `descending` | `docs/DATA-MODEL.md` §2.9 `SortField` / `SortDirection` |
| `theme` / `toolbar_position` | `light`/`dark`/`system`；`top`/`bottom`/`side` | `docs/DATA-MODEL.md` §2.9 |
| `logging.level` | `error` / `warn` / `info` / `debug` | `docs/DATA-MODEL.md` §2.9 `LogLevel` |
| `exclusions.paths` | **唯一允许出现绝对路径的字段**（属用户数据，不参与便携迁移）；日志/缓存/备份路径一律由运行时按数据根计算，不写入配置 | `docs/DATA-MODEL.md` §2.9 末段、`docs/ARCHITECTURE.md` ADR-004 |
| `telemetry.enabled` | 恒为 `false`（不采集遥测，仅占位以明确关闭语义） | `docs/DATA-MODEL.md` §2.9；`docs/PRD.md` NFR-08 |

### 1.3 两种运行形态下的配置文件位置

| 运行形态 | 配置文件 | 数据根（缓存/日志/图标/备份/隔离区/追踪） | 依据 |
| --- | --- | --- | --- |
| 安装模式（默认） | `%APPDATA%\rust-uninstaller\config.json` | `%LOCALAPPDATA%\rust-uninstaller\` | `docs/ARCHITECTURE.md` §9.6；`docs/DATA-MODEL.md` §6 |
| 便携模式 | `<exe_dir>\data\config.json` | `<exe_dir>\data\` | `docs/ARCHITECTURE.md` §9.6、§15.4 |
| 只读介质（便携探测写入失败） | 不落盘（内存运行），退出时提示未保存 | — | `docs/ARCHITECTURE.md` §9.6；`docs/PRD.md` AC-12-4 |

### 1.4 配置损坏后的恢复：目录示意

`【规划示例·M1 后可用】`——`ConfigService::load()` 解析失败时：把损坏文件重命名为 `config.corrupt.<ts>.json`，写入默认配置并记 Warn 日志（`docs/ARCHITECTURE.md` §9.6 损坏恢复；`docs/PRD.md` FR-09 异常分支、NFR-07）。保留最近 3 份（`docs/DATA-MODEL.md` §7）。

```text
%APPDATA%\rust-uninstaller\
├─ config.json                       # 重建后的默认配置（见 §1.1）
├─ config.corrupt.1798588800.json    # 最近一次损坏副本（原文件重命名而来，内容原样保留）
├─ config.corrupt.1798502400.json    # 较早副本
└─ config.corrupt.1798416000.json    # 最旧副本（超过 3 份时按时间删除最旧的）
```

- `<ts>` 为恢复时刻的时间戳（本示例沿用整型 Unix 秒，与数据根其它时间戳口径一致；具体格式在 M1 由 `config/paths.rs` 固化并回写 `docs/ARCHITECTURE.md` §9.6）。
- 便携模式下上述文件全部位于 `<exe_dir>\data\`。
- **不要手工复制其它机器的 `config.json` 覆盖后继续使用**：`exclusions.paths` 可能指向本机不存在或受保护的路径；先比对再改（安全边界见 §7）。

### 1.5 如何核对你的配置

M1 起可用以下只读方式核对（`【规划示例·M1 后可用】`）：

1. 打开 `preferences-dialog`（快捷键 F9），逐项与配置文件对照；保存后重启确认值持久化（`docs/UI-UX-SPEC.md` §4.8）；
2. 确认文件为 UTF-8 无 BOM、缩进 2 空格、字段无增删（`docs/DATA-MODEL.md` §6.2 说明）；
3. 故意把 `language` 改为非法值（如 `"zh-cn"`）验证回退：日志出现 `error.config.language_invalid` 的 Warn 记录，同目录出现 `config.corrupt.<ts>.json`（`docs/ARCHITECTURE.md` §15.6）。

---

## 2. 便携模式目录布局

`【规划示例·M1 后可用】`（便携包在 M5 交付；布局与相对路径规则自 M1 起按便携设计）

```text
<E:\rust-uninstaller-portable>\          # 任意可写介质（U 盘 / 本地目录），换盘符后偏好仍保留
├─ rust-uninstaller-portable.exe         # 便携版产物（manifest = asInvoker，见 docs/ARCHITECTURE.md §15.4）
├─ portable.flag                         # 便携标记文件（存在即按便携模式运行，见 §9.6 探测规则）
├─ README.txt                            # 便携包内说明（打包项，见 §12）
└─ data\
   ├─ config.json                        # AppConfig（§1.1；不写任何系统绝对路径）
   ├─ cache.db                           # SQLite（WAL 优先；介质不支持 WAL 时自动回退 DELETE）
   ├─ logs\
   │  ├─ session-<ts>.log                # 运行日志（结构化文本，UTF-8）
   │  └─ crash-<ts>.log                  # 崩溃日志
   ├─ icons\                             # 图标缓存（<hex 前 16 位>_<size>.png，32px / 48px 两档）
   ├─ backups\<session_id>\<seq>-<sha256 前 8 位>.reg
   ├─ quarantine\<session_id>\...        # 隔离区（可选，默认关闭，cleanup.quarantine_files=false）
   ├─ trace\<session_id>.jsonl           # 追踪明细（JSONL，追加写）
   └─ exports\                           # 默认导出目录（用户可在 export-dialog 改）
```

> 目录名与文件命名均以 `docs/DATA-MODEL.md` §6 与 `docs/ARCHITECTURE.md` §15.4 为准：`backups\<session_id>\<seq>-<sha256 前 8 位>.reg`（如 `12-9ab3c4d5.reg`）、图标文件名 `<hex 前 16 位>_<size>.png`。

**「同目录不写注册表」的具体含义（可验收）**：

| 约束 | 说明 | 依据 |
| --- | --- | --- |
| 不写 `HKCU`/`HKLM` | 便携模式全部配置、缓存、日志、备份都在 `<exe_dir>\data\` 之下 | `docs/ARCHITECTURE.md` §9.6 |
| 不注册服务、不注册资源管理器右键、不建计划任务 | 安装包专有动作不出现在便携模式 | `docs/PRD.md` FR-12 规则 1、2；`docs/ARCHITECTURE.md` §12 |
| 禁用 `/uninstall_service` | 便携模式没有服务可卸载 | `docs/ARCHITECTURE.md` §9.6；`docs/PRD.md` FR-12 规则 2 |
| 不产生卸载信息键 | 便携包不解压安装，不写「应用和功能」条目 | `docs/PRD.md` AC-12-1；`docs/ROADMAP.md` M5 退出条件 |
| 介质不支持 WAL 时降级 | `PRAGMA journal_mode` 实际返回值非 `wal` 时自动 `DELETE` 并记 Info `db.journal_fallback` | `docs/ARCHITECTURE.md` §9.6 |
| 只读介质 | 探测到写入被拒（`ERROR_ACCESS_DENIED`/`ERROR_WRITE_PROTECT`）时进入内存运行、配置不落盘并提示 | `docs/ARCHITECTURE.md` §9.6；`docs/PRD.md` AC-12-4 |

**验证方式**：在快照虚拟机中记录运行前后的注册表与 `Get-Service` 差异（应为空），并确认配置与日志全部落在 `data\` 下（`docs/QA-PLAN.md` §3.4「便携包」冒烟；`docs/PRD.md` AC-12-1）。

---

## 3. 命令行示例

`【规划示例·M4/M5 后可用】`——公开参数见 `docs/PRD.md` FR-14 规则 1；逐参数语义、退出码与用法文本**以 `docs/CLI-REFERENCE.md` 为准**（本文不重复定义，也不假设输出文本）。

```text
rust-uninstaller.exe /startup
rust-uninstaller.exe /store_apps
rust-uninstaller.exe /install "D:\installers\ExampleStudio2026.exe"
rust-uninstaller.exe /install "D:\installers\ExampleStudio2026.exe" /install_log "D:\installers\ExampleStudio2026.install.log"
rust-uninstaller.exe /uninstall_service
```

| 参数 | 作用 | 交付里程碑 | 平台/模式限制 |
| --- | --- | --- | --- |
| `/startup` | 直接打开启动项（Startup）视图 | M5 | 全部模式可用 |
| `/store_apps` | 直接定位 Microsoft Store Apps 分组 | M5 | **Win8+ 才有 Appx 能力**；Win7 提示「当前系统不支持」（`docs/ARCHITECTURE.md` §15.5；`docs/PRD.md` Q-10） |
| `/install <setupfile>` | 启动安装追踪会话并运行安装程序 | M4 | Win8+ 用 `Microsoft-Windows-Kernel-File`/`-Kernel-Registry`；Win7 退化 `NT Kernel Logger` 独占会话，被占用则明示不可用（`docs/ARCHITECTURE.md` §9.4、§15.5；`docs/PRD.md` Q-02） |
| `/install_log <logfile>` | 与 `/install` 搭配，记录/引用安装日志 | M4 | 同上；日志路径在导出与日志中保留但用户名替换为 `%USER%`（`docs/DATA-MODEL.md` §4.4） |
| `/uninstall_service` | 卸载可选追踪服务 | M4 | **便携模式禁用**（`docs/ARCHITECTURE.md` §9.6）；服务不存在时提示并返回 0（幂等，`docs/PRD.md` FR-14 异常分支、AC-14-4） |

通用规则（`docs/PRD.md` FR-14 规则 3~5）：

- 参数**大小写不敏感**；重复参数以**最后一次**为准；未知参数输出用法说明并返回**非零**退出码。
- **退出码**：仅约定 **0 = 成功、非 0 = 失败**；具体数值集合与映射在 M4 实现时固化并回写 `docs/CLI-REFERENCE.md` §1.3（`docs/PRD.md` FR-14 与 `docs/ARCHITECTURE.md` 未规定完整取值集合）。脚本只判断「0 / 非 0」，不得硬编码具体数字，也不要依赖终端输出文本（`docs/CLI-REFERENCE.md` §1.3）。
- **单实例互斥**：已有实例运行时，参数被转发给现有实例后本进程正常退出，不产生重复窗口。
- `rust-uninstaller.exe /internal:pending-cleanup`（现行，`docs/CLI-REFERENCE.md` §3.2）等以 `/internal:` 开头的参数**是内部参数，不是公开 CLI**：仅供程序自身与安装包创建的计划任务调用，请勿在脚本、文档或界面中当作接口依赖（`docs/PRD.md` FR-14 规则 5；`docs/ARCHITECTURE.md` A-05）。原 `/internal:apply-op`（便携模式单动作提权写入）已按 **D6** 废除，程序不再提供该参数，也不存在任何「提权子进程写系统」的通路（`docs/CLI-REFERENCE.md` §3.1、§6）。

---

## 4. IT 管理员场景示例（PowerShell）

`【规划示例·标注里程碑后可用】`——本节三支脚本全部为**规划脚本**：仓库当前没有 `rust-uninstaller.exe`，脚本**无法运行**。每支脚本给出前置条件、步骤、预期结果与限制，并标注所依赖的里程碑。

### 示例 A：导出当前应用清单（只读）

`【规划示例·M1 后可用·只读核对】`

- **前置条件**：已安装的标准安装版（M1 起可用）；已完成一次扫描。
- **步骤**：先按 `docs/USER-GUIDE.md` 的导出流程在 GUI 中操作（`Ctrl+S` 打开 `export-dialog`，导出 HTML 列表报告）；然后用下面的只读脚本确认导出文件已落盘。
- **脚本化导出的边界**：`docs/PRD.md` FR-14 当前只定义 `/startup`、`/store_apps`、`/install`、`/install_log`、`/uninstall_service` 五个公开参数，**没有导出参数**；若后续版本在「命令行参考」中新增导出入口，需按 `docs/CLI-REFERENCE.md` 编写脚本，不得自行约定未文档化的参数。

```powershell
# 规划脚本（只读）：列出最近的导出与运行日志，确认 GUI 导出的产物位置
$dataRoot = Join-Path $env:LOCALAPPDATA 'rust-uninstaller'

# 1) 最近 5 个导出文件（默认导出目录 exports\，用户可在 export-dialog 改到别处）
Get-ChildItem -LiteralPath (Join-Path $dataRoot 'exports') -Filter *.html -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 5 Name, Length, LastWriteTime

# 2) 最近 3 个运行日志会话（确认导出前后有对应会话记录）
Get-ChildItem -LiteralPath (Join-Path $dataRoot 'logs') -Filter 'session-*.log' -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 3 Name, Length, LastWriteTime
```

- **预期结果**：列出的 HTML 文件时间与 GUI 导出操作一致；`logs\session-*.log` 中有对应会话。
- **限制**：HTML 报告**不包含** `uninstall_command` / `quiet_uninstall_command` 明文（`docs/DATA-MODEL.md` §4.1、§4.4；`docs/PRD.md` AC-08-1）；报告含本机软件清单信息，分享前请评估（`docs/RISKS.md` R-12）；本脚本只读取数据根，不修改任何状态。

### 示例 B：安装前开启追踪

`【规划示例·M4 后可用】`

- **前置条件**：安装版（含可选追踪服务时，右键入口可用）；已确认当前系统支持追踪（`docs/ARCHITECTURE.md` §15.5：Win8+ 用 `Microsoft-Windows-Kernel-File`/`-Kernel-Registry`，Win7 退化为 `NT Kernel Logger` 独占会话）。
- **步骤**：用 `/install` 指定待追踪的安装程序；需要把安装程序自身的日志一并纳入时追加 `/install_log <logfile>`。
- **预期结果**：追踪会话被记录，安装结束后该应用在列表中带 `Traced` 标记，残留复核窗口展示追踪来源项（`docs/PRD.md` FR-10、AC-10-2；`docs/ARCHITECTURE.md` §9.4）。
- **限制**：
  - 会话被占用或权限不足时**不启动安装**并给出降级提示（`docs/ARCHITECTURE.md` §10.4），不会假成功；
  - Win7 的 `NT Kernel Logger` 是**全系统唯一独占会话**，被其它工具占用时明示「追踪不可用」（`docs/ARCHITECTURE.md` §15.5；`docs/PRD.md` Q-02）；
  - 便携模式不安装可选追踪服务（`docs/ARCHITECTURE.md` §9.6），且 `/uninstall_service` 在便携模式被禁用；
  - 追踪记录路径无法完整还原时记 `partial_path`，这类条目**不进入清理默认勾选**（`docs/DATA-MODEL.md` §4.2 末条；`docs/PRD.md` Q-02）。

```powershell
# 规划脚本：M4 起可用；退出码仅判 0 / 非 0（具体数值集合以 docs/CLI-REFERENCE.md §1.3 为准）
$exe   = 'C:\Program Files\rust-uninstaller\rust-uninstaller.exe'
$setup = 'D:\installers\ExampleStudio2026.exe'
$log   = 'D:\installers\ExampleStudio2026.install.log'

# 1) 最小调用：仅追踪安装过程
& $exe /install $setup

# 2) 同时把安装程序自身的日志一并纳入追踪会话
& $exe /install $setup /install_log $log

# 3) 参数检查（大小写不敏感；重复参数以最后一次为准）
& $exe /INSTALL $setup      # 与 /install 等价（PRD FR-14 规则 3）
```

### 示例 C：清理后核对延迟删除回执（只读）

`【规划示例·M2 后可用·只读核对】`

- **前置条件**：本次卸载/清理中存在被占用而**排入重启延迟删除队列**的条目（`docs/PRD.md` FR-05 规则 5；`docs/ARCHITECTURE.md` §9.3）；机器已重启（或仍等待重启）。
- **步骤**：① 重启后在应用内查看 `pending-delete-panel` 的回执清单（`docs/UI-UX-SPEC.md` §4.4、§10）；② 需要留档时用下面的只读脚本核对计划任务与日志位置。
- **预期结果**：队列条目状态从 `queued` 变为 `done`（或保留 `failed` 并在界面提示手动处理）；重启兜底任务 `/internal:pending-cleanup` 由开机计划任务触发执行（`docs/ARCHITECTURE.md` §9.3、§6.4）。
- **限制**：**不要手工打开或编辑 `cache.db`**（见 §7）；回执的权威来源是应用界面与 `logs\session-*.log`；`pending_deletes` 的保留期见 `docs/DATA-MODEL.md` §7（`done` 30 天、`failed` 至用户处理或 90 天）。

```powershell
# 规划脚本（只读）：核对重启兜底计划任务与日志位置，不接触 cache.db
$dataRoot = Join-Path $env:LOCALAPPDATA 'rust-uninstaller'

# 1) 开机兜底任务（安装版创建；便携版不创建）
Get-ScheduledTask -TaskPath '\rust-uninstaller\' -ErrorAction SilentlyContinue |
    Select-Object TaskPath, TaskName, State

# 2) 最近 3 个运行日志（延迟删除的回执写入会话日志）
Get-ChildItem -LiteralPath (Join-Path $dataRoot 'logs') -Filter 'session-*.log' -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 3 Name, Length, LastWriteTime

# 3) 备份目录（延迟删除不产生备份；此处仅确认 .reg 备份会话仍可追溯）
Get-ChildItem -LiteralPath (Join-Path $dataRoot 'backups') -Directory -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 3 Name, LastWriteTime
```

> 说明：计划任务在执行 `rust-uninstaller.exe /internal:pending-cleanup` 时会以 `SYSTEM` 身份打开 `cache.db`；因此应用与任务可能同时访问数据库，实现按 `docs/ARCHITECTURE.md` §9.6 固定 `busy_timeout = 5000`、写入全部走事务与 `INSERT OR REPLACE` 幂等。用户侧无需（也不应）手工干预。

---

## 5. 数据格式示例

`【格式示例·当前不可执行】`——以下样本与 `docs/DATA-MODEL.md` 逐字段一致，可直接作为测试夹具的合法值；若文档示例变更，样本须同步更新（`docs/QA-PLAN.md` §5.3 约束、§5.4 对应关系）。

### 5.1 追踪 JSONL（`trace\<session_id>.jsonl`，每行一条 `TraceRecord`）

来源：`docs/DATA-MODEL.md` §6.3（与 §8.7 `TraceSession.session_id` 保持一致）。`\n` 换行、UTF-8，不省略字段。

```jsonl
{"record_id":"0f0c3a9e-1a2b-4c3d-8e9f-0a1b2c3d4e5f","session_id":"7b2f1c90-4a5b-4c6d-9e7f-0a1b2c3d4e5f","seq":1,"ts":1767225599,"ts_ms":120,"op":"create","target":"file","path":"C:\\Program Files\\Example\\app.exe","value_name":null,"old_path":null,"pid":5124,"tid":5128,"process_name":"setup.exe","parent_id":null,"role":"root_installer","resolved":true,"resolved_partial":false}
{"record_id":"1a2b3c4d-5e6f-4a7b-8c9d-0e1f2a3b4c5d","session_id":"7b2f1c90-4a5b-4c6d-9e7f-0a1b2c3d4e5f","seq":2,"ts":1767225600,"ts_ms":15,"op":"write","target":"registrykey","path":"HKLM\\SOFTWARE\\Example\\Settings","value_name":"InstallPath","old_path":null,"pid":5124,"tid":5128,"process_name":"setup.exe","parent_id":null,"role":"root_installer","resolved":true,"resolved_partial":false}
```

### 5.2 卸载日志条目（`UninstallLogEntry`）

来源：`docs/DATA-MODEL.md` §8.8 第二段。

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

### 5.3 残留清单 XML（`ExportFormat::Xml`）

来源：`docs/DATA-MODEL.md` §4.2（UTF-8、无 DTD、无命名空间前缀；属性值用序列化名；不导出 `uninstall_command`）。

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

- 本示例与 `docs/DATA-MODEL.md` §4.2 逐字一致：`application/@id` 与 `item/@id` 均取完整合法 UUID（8-4-4-4-12 小写），不省略字段值、不留省略占位（`docs/DATA-MODEL.md` §8 说明）；`docs/DATA-MODEL.md` §8 的完整示例（§8.1~§8.11）同样使用完整值，夹具以 §8 为准。
- 不变量：`totals` 必须等于各 `application` 小计之和（`docs/PRD.md` AC-08-2）；`resolved=false` 的追踪项不出现在 `item` 中，也不计入 `totals.items`（`docs/DATA-MODEL.md` §4.2 末条）。

### 5.4 CSV 表头与一行数据

来源：`docs/DATA-MODEL.md` §4.3（列定义）与 §8.11（一行示例）。文件为 UTF-8 **带 BOM**（`EF BB BF`），RFC 4180 转义。

```csv
group,name,version,publisher,size_bytes,size_is_estimated,install_date_utc,source,traced,recent_install
apps,Example Studio 2026,1.2.3,Example Corp,268435456,false,1796083200,registry_uninstall_64,true,true
```

启动项导出的列定义（`ExportModule::StartupList`，`docs/DATA-MODEL.md` §4.3）：

```text
name,publisher,command,source,scope,enabled
```

转义与注入防护（`docs/DATA-MODEL.md` §4.4）：字段含逗号/引号/换行时用 `"` 包裹且内部 `"` 双写；以 `=`、`+`、`-`、`@` 开头的单元格前插 `'`（防公式注入）；`command` 同样经过脱敏规则。

---

## 6. 贡献者入门示例（M1 落地后可用）

`【规划示例·M1 后可用】`——**三 crate 工作区已落盘（T07），以下命令已可执行**：`cargo fmt --all`/`cargo clippy --workspace --all-targets`/`cargo test -p uninstaller-core` 已在 GNU + `rust-lld` 下实测通过；`cargo test --workspace` 与需要链接的 `cargo build` 仍待 Windows SDK（`docs/STATE.md` §2 第 7 条、§3 第 1 条）。命令与阈值**逐字引用** `docs/ARCHITECTURE.md` §15.3/§15.4 与 `docs/QA-PLAN.md` §3.2/§3.3，未自创命令；新增或修改门禁必须先改 `docs/QA-PLAN.md` §3 与 `docs/ARCHITECTURE.md` §15.3。

### 6.1 本地提交前（非阻断，`docs/QA-PLAN.md` §3.1）

```text
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p uninstaller-core
```

### 6.2 PR 门禁（阻断项，`docs/QA-PLAN.md` §3.2 与 `docs/ARCHITECTURE.md` §15.3 一致）

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit
cargo cyclonedx
cargo llvm-cov -p uninstaller-core     --fail-under-lines 80
cargo llvm-cov -p uninstaller-platform --fail-under-lines 60
cargo llvm-cov -p uninstaller-app      --fail-under-lines 40
```

| 门禁 | 判定 | 说明 |
| --- | --- | --- |
| GATE-01 格式 / GATE-02 静态检查 / GATE-03 测试 | 失败即阻断 | `unwrap_used` 与 `undocumented_unsafe_blocks` 为 deny 级 |
| GATE-04 覆盖率（`uninstaller-core` ≥80%） | 失败即阻断 | 唯一阻断的覆盖率门禁 |
| GATE-05 覆盖率（platform ≥60% / app ≥40%） | **不阻断**，仅趋势 | CI 中 `continue-on-error: true` 并归档 lcov |
| GATE-06 `cargo deny check` / GATE-07 `cargo audit` / GATE-08 SBOM | 失败即阻断 | `cargo cyclonedx` 归档 SBOM、`Cargo.lock`、exe 与 sha256 |

### 6.3 构建矩阵（`docs/ARCHITECTURE.md` §15.4；`docs/QA-PLAN.md` §3.3）

```text
# 安装模式（默认 feature = manifest-installed）
cargo build --release -p uninstaller-app
cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc
cargo build --release -p uninstaller-app --target i686-pc-windows-msvc

# 便携模式（manifest-portable）
cargo build --release -p uninstaller-app --no-default-features --features manifest-portable
cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc --no-default-features --features manifest-portable
cargo build --release -p uninstaller-app --target i686-pc-windows-msvc --no-default-features --features manifest-portable

# 反向用例 B5：两个 feature 同时开启必须失败（build.rs 互斥检查）
cargo build -p uninstaller-app --features manifest-installed,manifest-portable
```

- 默认 feature 为 `manifest-installed`；`manifest-portable` 产出 `rust-uninstaller-portable.exe`（`docs/ARCHITECTURE.md` §15.4）。
- 工具链由 `rust-toolchain.toml` 固定（`channel = "1.99"`，用户裁决 D2；`eframe 0.38.1` 的 MSRV 为 1.95、`windows 0.101` 为 1.85，本仓库按裁决上修至 1.99），**不要在本地或 CI 里 `rustup update`**（`docs/ARCHITECTURE.md` §15.2）。
- 全局禁用 wgpu：`eframe` 必须 `default-features = false` 且启用 `glow`（`docs/ARCHITECTURE.md` §15.1；`docs/RISKS.md` R-13）。

### 6.4 单测夹具与文档示例的关系

`tests/fixtures/json/` 的纯逻辑夹具与 `docs/DATA-MODEL.md` §8.1~§8.11 的示例**逐字段一致**（`docs/QA-PLAN.md` §5.3）；本文件 §5 的样本同样取自该文档，可作为「导出/日志格式」类用例的对照基线。夹具目录规划路径见 `docs/QA-PLAN.md` §5.3（M1 落地创建）。

---

## 7. 常见错误示例与安全反例

下表每一行都是**禁止做法**与**正确替代**；软件实现与运维脚本都适用。

| # | 禁止做法（反例） | 后果 | 正确做法 | 依据 |
| --- | --- | --- | --- | --- |
| 7.1 | 手工打开或编辑 `cache.db`（用 SQLite 客户端直接改行、删表、改 `PRAGMA user_version`） | `cache.db` 是**缓存副本**而非权威数据：解析/打开失败会被重命名后重建，手工修改会在缓存失效（指纹变化、TTL 7 天、F5 重扫）时被覆盖，且可能让迁移逻辑读到陈旧结构 | 通过界面或（M5 起的）CLI 操作；确需重建时先退出程序再删除 `cache.db`（`cache.db-wal`/`cache.db-shm` 一并删除），下次启动自动重建 | `docs/ARCHITECTURE.md` §9.6；`docs/DATA-MODEL.md` §7 |
| 7.2 | 绕过策略网关直接删文件/删注册表（例如自写脚本删除注册表键，或调用 `reg delete` 处理「残留项」） | 跳过白名单/黑名单、重解析点防穿越、`.reg` 备份与审计，可能删除系统关键项或共享组件，且无回执、无日志 | 走唯一写路径：`UI/编排 → CleanupPlanner → PolicyGateway.precheck → ProtectedOps → Audit`；受保护项一律 `critical + locked` | `docs/ARCHITECTURE.md` §8（§8.2、§8.3、§8.4）；`docs/RISKS.md` R-01 |
| 7.3 | 把 `uninstall_command` / `quiet_uninstall_command` 明文写进导出文件、报告、工单或截图 | 泄露本机路径、内网安装服务器地址或嵌入的许可证参数 | HTML/XML/CSV 结构上不含该字段；日志只记脱敏后的 `command_sanitized`；命令行参数匹配 `password`/`token`/`key`/`license` 等名称时值替换为 `***`，用户名替换为 `%USER%` | `docs/DATA-MODEL.md` §4.1、§4.4；`docs/ARCHITECTURE.md` §9.7；`docs/RISKS.md` R-12 |
| 7.4 | 以管理员身份**长期运行便携版**（右键「以管理员身份运行」、或把便携目录改成 `requireAdministrator` 清单） | 违背最小权限模型与便携零例外（D6）：便携模式定位是 `asInvoker` 且**不做任何提权写入**，长期提权扩大误操作面，且与「便携不写系统区域」的前提冲突 | 便携模式保持 `asInvoker`，**不提供单动作提权写入**：需管理员权限的写入/卸载动作（写 HKLM、删除系统目录/受保护目录、服务/驱动操作、Win7 托管启动项禁用）在便携模式直接拒绝并说明原因，提示改用标准安装版；安装版由 `requireAdministrator` 清单覆盖（拒绝 UAC 时进程不被创建） | `docs/ARCHITECTURE.md` ADR-006、§6.6；`docs/PRD.md` FR-13、Q-09、Q-12、NFR-03；`docs/CLI-REFERENCE.md` §3.1（D6：`/internal:apply-op` 已废除） |
| 7.5 | 直接用 `RegSaveKeyExW` 或自写二进制 hive 备份替代 `.reg` | 需 `SeBackupPrivilege`/`SeRestorePrivilege`，产出不可读、普通用户无法自助恢复，与「人工可读、可双击恢复」目标冲突 | 删除注册表键前用 `reg.exe export` 或自写 `.reg` 文本导出（UTF-16LE，`Windows Registry Editor Version 5.00` 头）；**备份失败即中止该分支删除** | `docs/ARCHITECTURE.md` ADR-008、§8.4 |
| 7.6 | 自己往 `PendingFileRenameOperations` 里写入目录项，或声称「目录已在重启后删除」 | 该机制只有**文件级**可靠（`Smss.exe` 启动早期顺序处理），非空目录/符号链接语义随版本不一致且**无回执** | 文件级交原生机制（`MoveFileExW(..., MOVEFILE_DELAY_UNTIL_REBOOT)`），目录写入自有 `pending_deletes` 队列，由开机计划任务 `/internal:pending-cleanup` 自底向上删除并写回执 | `docs/ARCHITECTURE.md` §9.3、§6.4；`docs/PRD.md` Q-01、AC-05-4；`docs/DATA-MODEL.md` §2.8 |
| 7.7 | 在便携模式或只读介质上依赖 `data\` 写入成功（脚本无条件假定配置已保存） | 便携目录只读时程序进入内存运行、配置不落盘（退出时提示未保存），脚本会读到旧配置 | 交付脚本前先检查 `data\config.json` 的可写性与时间戳；只读场景按 AC-12-4 的提示流程处理 | `docs/ARCHITECTURE.md` §9.6；`docs/PRD.md` AC-12-4 |
| 7.8 | 在界面或报告里用 emoji 充当图标/状态标记，或把界面文案硬编码进代码 | 违背视觉规范（图标一律内置单色矢量、状态用文本+颜色），破坏 i18n 三语一致与可访问名 | 状态用文本 + 颜色 + 语义 id（如 `risk-badge`）；文案全部走 i18n 键（`error.`/`log.`/`dialog.` 等域前缀） | `docs/UI-UX-SPEC.md` §7.4、§10；`docs/ARCHITECTURE.md` §15.6 |

---

**相关文档**：`docs/USER-GUIDE.md`（逐功能操作步骤）、`docs/CLI-REFERENCE.md`（命令行参数与退出码）、`docs/QA-PLAN.md`（夹具与验收用例）、`docs/DATA-MODEL.md`（字段与导出 schema 的权威定义）、`docs/ARCHITECTURE.md`（实现约束与 M1 启动基线）。
