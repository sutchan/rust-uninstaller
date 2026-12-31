# 命令行参考（CLI Reference）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/CLI-REFERENCE.md` |
| 产品版本 | `0.1.0`（修订 1） |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 已交付（规划稿·设计期参考）：命令在 M4/M5 随实现交付，行为以 `docs/PRD.md` FR-14 与最终实现为准 |
| 责任人 | 高见远（架构师） |
| 读者 | IT 管理员与高级用户、自动化脚本作者 |
| 需求来源 | `docs/PRD.md` FR-14（命令行与系统工具集成）、FR-10（Install Tracker）、FR-12（便携模式）、FR-13（权限与 UAC） |
| 实现依据 | `docs/ARCHITECTURE.md` §6.6（提权）、§9.3（延迟删除兜底）、§9.4（ETW 追踪）、§10.4（追踪时序）、§15.4（构建配置与产物）、§15.6（错误码） |
| 交付状态 | 仓库已有 M1 首批源码（三 crate 工作区 + `crates/uninstaller-core` 规则基座），但**尚无 `rust-uninstaller.exe` 可执行产物**（B1~B4 链接受缺 Windows SDK 阻塞，`docs/STATE.md` §3 第 1 条），本文全部命令**当前不可运行**；M4/M5 落地后按需求回写实际行为与退出码（回写规则见 §7） |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0 | 高见远 | 初版：按 PRD FR-14/FR-10/FR-12 与 ARCHITECTURE §6.6/§9.3/§9.4/§15 定义调用约定、五个公开参数、两个内部参数、模式差异与安全审计要求；退出码仅记录 PRD/ARCH 已明确的部分，未定义部分标注 M4 固化 |
| 2026-12-30 | v0.1.0 | 高见远 | 文档状态口径与 README 索引统一为「已交付（规划稿·设计期参考）」；随 `docs/PRD.md` FR-14 修订 3 同步：§1.3 改为「0 = 成功、非 0 = 失败」并由 M4 固化取值集合回写本节（引 FR-14 规则 6、AC-14-1），§3.2 模式限制补引 FR-14 规则 5（便携模式拒绝执行）；参数语法与行为未改 |
| 2026-12-30 | v0.1.0 | 高见远 | **按 D6 废除 `/internal:apply-op`、按 D5 改写 UAC 语义**：§3.1 改为「已废除」说明（无请求/结果文件、无 schema 与令牌校验、无提权子进程，便携模式下需管理员权限的动作禁用并提示改用标准安装版）；§3 引言删除「手工构造请求文件调用 apply-op」提示；§4 差异表把「拒绝 UAC / 未提权」改为 asInvoker 形态并新增「标准安装版拒绝 UAC → 进程不被创建」行；§2.3/§2.4 权限行与 §5.1、§6、§7 同步；§1.1 无变化（两形态参数集仍相同） |

## 目录

- [1. 调用约定](#1-调用约定)
  - [1.1 可执行文件与分发形态](#11-可执行文件与分发形态)
  - [1.2 参数书写规则](#12-参数书写规则)
  - [1.3 输出与退出码](#13-输出与退出码)
  - [1.4 单实例与参数转发](#14-单实例与参数转发)
- [2. 用户命令参考](#2-用户命令参考)
  - [2.1 /startup](#21-startup)
  - [2.2 /store_apps](#22-store_apps)
  - [2.3 /install 与 /install_log](#23-install-与-install_log)
  - [2.4 /uninstall_service](#24-uninstall_service)
  - [2.5 脚本示例（规划示例，M4/M5 后可用）](#25-脚本示例规划示例m4m5-后可用)
- [3. 内部参数（非用户接口）](#3-内部参数非用户接口)
  - [3.1 /internal:apply-op（已废除）](#31-internalapply-op已废除)
  - [3.2 /internal:pending-cleanup](#32-internalpending-cleanup)
- [4. 平台与运行模式差异](#4-平台与运行模式差异)
- [5. 安全与审计](#5-安全与审计)
  - [5.1 请求与参数校验](#51-请求与参数校验)
  - [5.2 日志与脱敏](#52-日志与脱敏)
  - [5.3 备份、隔离区与失败处理](#53-备份隔离区与失败处理)
  - [5.4 合规边界](#54-合规边界)
- [6. 与文档结构的对应关系](#6-与文档结构的对应关系)
- [7. 回写规则与相关文档](#7-回写规则与相关文档)

---

## 1. 调用约定

### 1.1 可执行文件与分发形态

| 项 | 说明 | 依据 |
| --- | --- | --- |
| 可执行文件 | 单一二进制 `rust-uninstaller.exe`（不拆 DLL、不依赖额外运行库，MSVC 静态 CRT） | `docs/PRD.md` §1.3；`docs/ARCHITECTURE.md` §4.1 |
| 安装模式（默认） | Inno Setup 安装包安装到 `Program Files`，产物名 `rust-uninstaller.exe`，清单 `requireAdministrator` | `docs/ARCHITECTURE.md` §12、§15.4 |
| 便携模式 | zip 解压即用，产物名 `rust-uninstaller-portable.exe`，清单 `asInvoker`，同目录放置 `portable.flag` | `docs/ARCHITECTURE.md` §15.4；`docs/PRD.md` FR-12 |
| 参数集 | 两种形态的**命令与参数完全相同**，差异仅在系统写入与服务相关能力（见 §4） | `docs/PRD.md` FR-12 规则 1、规则 2 |
| 系统工具入口 | 任务计划程序入口与 Windows 组件入口属系统工具集成（非命令行参数），随 M5 交付；替换系统「添加/删除程序」为 P3 条件能力，不作为 GA 门槛 | `docs/PRD.md` FR-14 规则 2；`docs/ROADMAP.md` M5 |

### 1.2 参数书写规则

1. 参数**大小写不敏感**（`/STARTUP` 与 `/startup` 等价）；重复参数以**最后一次**为准（`docs/PRD.md` FR-14 规则 3）。
2. 无参数启动 = 打开主窗口（`docs/ARCHITECTURE.md` §10.1 的 `CliCommand` 默认 `OpenMain`）。
3. **未知参数**：输出用法说明并返回**非零**退出码；不启动任何操作（`docs/PRD.md` FR-14 规则 3、AC-14-2）。
4. 本文**不定义未在 `docs/PRD.md` FR-14 列出的开关**：当前公开参数仅 `/startup`、`/store_apps`、`/install`、`/install_log`、`/uninstall_service` 五个，脚本不得依赖任何其他参数（含 `/internal:*`，见 §3）。
5. 带路径的参数值包含空格时必须加引号（Windows 命令行通用规则）；路径长度受 Win32 路径上限约束（长路径声明见 `docs/ARCHITECTURE.md` §4.2 的 `app.manifest` 说明）。

### 1.3 输出与退出码

**输出**：本程序是图形界面程序。若裸进程由命令行启动，其自身启动的界面窗口与终端输出之间**没有从属关系**；因此脚本需要捕获输出时，应通过重定向（如 `cmd /c "... > out.txt 2>&1"` 或 `Start-Process -Wait -RedirectStandardOutput`）获取，并**以退出码而非终端文本**判定成败。（渲染不可用时进入独立错误界面并给出「使用 CLI 参数」建议，见 `docs/UI-UX-SPEC.md` §5.1。）

**退出码**——口径见 `docs/PRD.md` FR-14 规则 6：**「0 = 成功、非 0 = 失败」**；**完整的退出码取值集合与数值映射不在需求层面规定，由 M4 实现时固化并以本文回写**（脚本在此之前只应判断「0 / 非 0」，不得硬编码具体数字，见 `docs/PRD.md` FR-14 规则 6、AC-14-1）。下表列出现已明确的语义：

| 情形 | 退出码语义 | 依据 |
| --- | --- | --- |
| 无参数启动主窗口（首实例） | 进程随主窗口生命周期结束 | `docs/ARCHITECTURE.md` §10.1 |
| 已有实例在运行，参数被成功转发 | 0（转发后本进程立即正常退出） | `docs/PRD.md` FR-14 规则 4；`docs/ARCHITECTURE.md` §10.1「转发参数并 exit 0」 |
| 未知参数 | 非零（并输出完整用法说明） | `docs/PRD.md` FR-14 规则 3、AC-14-2 |
| `/install` 缺少安装程序路径或路径不存在 | 非零（输出错误，不启动追踪会话） | `docs/PRD.md` FR-14 异常分支 |
| `/uninstall_service` 时服务不存在 | 0（提示「服务不存在」，幂等） | `docs/PRD.md` FR-14 异常分支、AC-14-4 |
| `/uninstall_service` 在便携模式被拒绝 | 非零（明确拒绝并说明原因；**具体取值 M4 固化**） | `docs/PRD.md` FR-12 规则 2；`docs/QA-PLAN.md` §6.15 TC-CLI-008 |
| 参数转发失败（命名管道不可用/权限不足） | 提示后启动新实例 | `docs/PRD.md` FR-14 异常分支；`docs/QA-PLAN.md` §6.15 TC-CLI-009 |
| 其余运行期失败（权限、能力不支持、ETW 不可用等） | **未规定**，M4 固化后回写本表 | `docs/ARCHITECTURE.md` §15.6（错误码为日志与界面字段，未绑定进程退出码） |

> 说明：界面内的错误展示使用 `docs/ARCHITECTURE.md` §15.6 的稳定错误码字符串（如 `policy.protected_hit`）与 `0x` 十六进制 `HRESULT`/`GetLastError` 原值；**错误码与进程退出码是两套体系**，不要混用。CLI 的用法说明与错误文案同样走 i18n 键（键命名规则见 `docs/ARCHITECTURE.md` §15.6），随界面语言设置输出。

### 1.4 单实例与参数转发

- **互斥**：同一会话内只允许一个实例存在；实现为命名管道（`\\.\pipe\…`），由 `crates/uninstaller-app/src/single_instance.rs` 持有，**不监听任何 TCP/UDP 端口、不发起出站连接**（`docs/PRD.md` FR-14 规则 4；`docs/ARCHITECTURE.md` §4.2、§10.1；`docs/QA-PLAN.md` §6.15 TC-CLI-007）。管道名称在当前文档中仅以 `pipe_name` 形式出现，具体命名由 M4 实现固化，不构成脚本接口。
- **转发**：已有实例运行时，新进程把参数转发给现有实例后**正常退出**，由现有实例切换视图或执行动作，不产生第二个窗口（`docs/PRD.md` FR-14 规则 4、AC-14-3）。
- **转发失败**：提示后启动新实例（`docs/PRD.md` FR-14 异常分支；`docs/QA-PLAN.md` §6.15 TC-CLI-009）。
- **脚本影响**：批量脚本可安全重复调用同一参数（例如 `/startup`），不会堆积多个窗口；但**动作型参数**（`/install`、`/uninstall_service`）被转发到现有实例执行，脚本无法只靠自身返回值判断动作是否完成，需以界面/日志/队列状态为准（日志位置见 §5.2）。

---

## 2. 用户命令参考

> 五个公开参数的**语法**来自 `docs/PRD.md` FR-14 规则 1；逐参数细节如下。**里程碑分布**：`/install`、`/install_log`、`/uninstall_service` 随 FR-10 在 **M4** 先行交付；`/startup`、`/store_apps` 在 **M5** 交付；FR-14 的整体验收仍在 M5 完成（`docs/PRD.md` FR-14 规则 1；`docs/ROADMAP.md` M4/M5 交付物）。

### 2.1 `/startup`

| 项 | 内容 |
| --- | --- |
| 语法 | `rust-uninstaller.exe /startup` |
| 作用 | 直接打开启动项（Startup）视图 |
| 行为 | 首实例：主窗口装载后切换到 Startup 视图（`startup-list` + `startup-detail-panel` + `startup-action-bar`，见 `docs/UI-UX-SPEC.md` §3.2）；已有实例：转发该参数并切换视图 |
| 参数 | 无 |
| 平台/版本条件 | Win7 及以上均可用；Win8+ 的启停状态与任务管理器「启动」页同源（`StartupApproved`），Win7 由本工具托管并明示（`docs/PRD.md` FR-11 规则 3、AC-11-1） |
| 里程碑 | **M5** |
| 示例 | `rust-uninstaller.exe /startup` |
| 相关需求 | FR-14 规则 1、AC-14-1；FR-11 |

### 2.2 `/store_apps`

| 项 | 内容 |
| --- | --- |
| 语法 | `rust-uninstaller.exe /store_apps` |
| 作用 | 直接定位 Microsoft Store Apps 分组（`group-switcher` 的 Store 组） |
| 行为 | 首实例：进入主视图并选中 Store 分组；**能力不可用时**（Win7 无 Appx 能力）提示「当前系统不支持 Microsoft Store Apps」，不渲染空分组；已有实例：转发该参数 |
| 参数 | 无 |
| 平台/版本条件 | **Win8 及以上**（Win7 无 `PackageManager`/Appx 能力，见 `docs/ARCHITECTURE.md` §15.5 能力表与 `docs/PRD.md` Q-10） |
| 里程碑 | **M5** |
| 示例 | `rust-uninstaller.exe /store_apps` |
| 相关需求 | FR-14 规则 1、AC-14-1；FR-01（Store 分组） |

### 2.3 `/install` 与 `/install_log`

| 项 | 内容 |
| --- | --- |
| 语法 | `rust-uninstaller.exe /install <setupfile> [/install_log <logfile>]` |
| 作用 | 启动安装追踪（Install Tracker）会话并运行指定安装程序，结束后把追踪记录关联到应用条目（`Traced=true`） |
| 行为 | ① 建立 ETW 实时会话（`docs/ARCHITECTURE.md` §9.4）；② 在 Job Object 内拉起安装程序并等待退出（§5.4）；③ 事件流解析为 `TraceRecord` 写入 JSONL 与 SQLite；④ 结束后 `link_to_app` 关联应用并回传记录数/降级项（§10.4） |
| 参数 | `<setupfile>`：安装程序路径，**必填**；缺失或路径不存在 → 输出错误并返回**非零**，不启动会话（`docs/PRD.md` FR-14 异常分支）。`<logfile>`：安装程序自身的日志路径，**可选**，仅随 `/install` 使用 |
| 平台/版本条件 | **Win8+**：`Microsoft-Windows-Kernel-File` / `-Kernel-Registry` 实时会话；**Win7**：退化为 `NT Kernel Logger` 独占会话，被其他工具占用时明示「当前系统上追踪不可用（会话被占用）」，**不静默降级为看似成功**（`docs/ARCHITECTURE.md` §9.4、§15.5） |
| 权限 | 建立内核事件会话需管理员：**标准安装版**（`requireAdministrator`）已满足，用户拒绝 UAC 时 Windows **不创建进程**，不会进入本流程；**asInvoker 形态**（便携模式已单独禁用追踪、非管理员组成员、策略禁止提权）不可用，按 `docs/PRD.md` FR-13 只读降级提示（D5 方案 A） |
| 模式限制 | **便携模式不提供追踪**（不安装可选追踪服务、不建立追踪会话，`docs/PRD.md` FR-12 规则 2） |
| 里程碑 | **M4**（随 FR-10） |
| 示例 | `rust-uninstaller.exe /install "D:\installers\ExampleStudio2026.exe"`；`rust-uninstaller.exe /install "D:\installers\ExampleStudio2026.exe" /install_log "D:\installers\ExampleStudio2026.install.log"` |
| 相关需求 | FR-14 规则 1、AC-14-1；FR-10 规则 1~5、AC-10-1~AC-10-3 |

**追踪降级与不完整数据的处理**：会话被占用、系统策略禁用 ETW、权限不足 → 给出明确原因提示且**不启动安装**（`docs/ARCHITECTURE.md` §10.4）；事件字段缺失导致路径无法完整还原时记 `partial_path`，此类条目**不进入清理默认勾选**（`docs/PRD.md` Q-02；`docs/DATA-MODEL.md` §3.4）。

**`/install_log` 的边界**：它只登记「安装程序自身日志的路径」用于归属与排障，**不解析安装程序日志作为追踪数据来源**（追踪数据来源是 ETW，`docs/ARCHITECTURE.md` §9.4）；日志路径在导出与运行日志中保留，但用户名按 `%USER%` 脱敏（`docs/DATA-MODEL.md` §4.4）。

### 2.4 `/uninstall_service`

| 项 | 内容 |
| --- | --- |
| 语法 | `rust-uninstaller.exe /uninstall_service` |
| 作用 | 卸载可选的用户态追踪服务，并删除开机兜底计划任务 `\rust-uninstaller\PendingDeleteCleanup`（等效于标准安装模式提供的 `RemoveService.cmd`） |
| 行为 | 停止并删除服务 → 删除计划任务 → 输出结果；**服务或任务不存在时提示「服务不存在」并返回 0（幂等）** |
| 参数 | 无 |
| 平台/版本条件 | 仅**标准安装模式**存在该服务；服务为**可选安装、非追踪必需**（`docs/PRD.md` FR-10 规则 6） |
| 模式限制 | **便携模式禁用**：明确拒绝并说明原因，不执行任何服务/计划任务操作（`docs/PRD.md` FR-12 规则 2；`docs/QA-PLAN.md` §6.15 TC-CLI-008） |
| 权限 | 删除服务需管理员：**标准安装版**已满足（拒绝 UAC 时进程不启动）；**asInvoker 形态**不可用，按 `docs/PRD.md` FR-13 只读降级提示（D5 方案 A） |
| 里程碑 | **M4**（随 FR-10） |
| 示例 | `rust-uninstaller.exe /uninstall_service` |
| 相关需求 | FR-14 规则 1、AC-14-1、AC-14-4；FR-10 规则 6、AC-10-4；FR-12 规则 3 |

**卸载该服务后的能力变化**（须在脚本中预期）：资源管理器右键「Install & Trace」与托盘入口**不再免 UAC**（改为每次提权）；重启后延迟删除失去 SYSTEM 兜底，降级为「下次登录后由本程序执行」（`docs/ARCHITECTURE.md` §9.3；`docs/PRD.md` FR-10 规则 6）。

### 2.5 脚本示例（规划示例，M4/M5 后可用）

> 以下脚本**当前不能运行**（仓库无 `rust-uninstaller.exe`）。示例只使用 PRD 已定义的参数，退出码只判断「0 / 非 0」（见 §1.3）。可运行的等价操作路径见 `docs/EXAMPLES.md` §3~§4。

```powershell
# 规划脚本 1：安装前开启追踪，并检查参数错误（M4 起可用）
$exe = 'C:\Program Files\rust-uninstaller\rust-uninstaller.exe'
& $exe /install 'D:\installers\ExampleStudio2026.exe' /install_log 'D:\installers\ExampleStudio2026.install.log'
if ($LASTEXITCODE -ne 0) { Write-Warning "追踪未启动，退出码 $LASTEXITCODE；请检查路径与管理员权限" }

# 规划脚本 2：卸载可选追踪服务（M4 起可用；重复执行幂等，服务不存在时返回 0）
& $exe /uninstall_service
if ($LASTEXITCODE -eq 0) { '服务与 PendingDeleteCleanup 计划任务已处理（或本就不存在）' }

# 规划脚本 3：未知参数探测（M5 起可用）
& $exe /not-a-real-switch
if ($LASTEXITCODE -ne 0) { '如预期：未知参数返回非 0 并输出用法说明' }
```

```bat
REM 规划脚本 4：跳转到启动项视图（M5 起可用；已有实例时参数被转发，本进程正常退出）
rust-uninstaller.exe /startup
```

---

## 3. 内部参数（非用户接口）

以下参数由程序自身与安装包创建的计划任务调用，**不属于公开 CLI**：不出现在帮助、文档与界面中，也不构成任何脚本接口；`docs/PRD.md` FR-14 规则 5 明确其边界。**禁止手工调用** `/internal:pending-cleanup`——它按队列执行删除，绕过界面复核流程。

> **D6 变更（2026-12-30）**：原 `/internal:apply-op`（便携模式单动作提权写入）**已废除**，程序不再提供该参数，也不存在任何「提权子进程写系统」的通路；便携模式下需管理员权限的动作一律禁用并提示改用标准安装版。见 §3.1。

### 3.1 `/internal:apply-op`（已废除）

| 项 | 内容 |
| --- | --- |
| 状态 | **已废除，不提供该参数**（用户裁决 **D6 = 便携零例外硬约束**；`docs/ARCHITECTURE.md` §6.6、ADR-006） |
| 原用途（历史） | 曾计划用于「便携模式下由 `asInvoker` 主进程经 `ShellExecuteExW(runas)` 拉起提权子进程执行单个受保护操作」 |
| 废除原因 | 便携零例外：便携版主进程与任何子进程均不得写 `HKCU`/`HKLM`、系统服务与计划任务；提权子进程等价于为便携模式开后门（`docs/PRD.md` FR-12 规则 2、FR-13 规则 2） |
| 现行行为 | 该参数**不作为可用参数提供**；传入时按**未知参数**处理（输出用法提示并以非零退出，不执行任何操作、不写系统） |
| 替代路径 | ① 需管理员权限的动作（写 HKLM、删除系统/受保护目录、服务/驱动操作、Win7 托管启动项禁用等）在便携模式下**禁用并提示改用标准安装版**；② `asInvoker` 形态（非管理员组成员、策略禁止提权）可经「以管理员身份重新启动」重新以管理员身份打开程序（`ElevationProvider::relaunch_elevated`，`docs/ARCHITECTURE.md` §6.6），拒绝 UAC 即保持只读 |
| 不再定义的内容 | 请求文件/结果文件格式、操作白名单、单次令牌校验等设计**随废除一并作废**；仓库中不再存在任何请求文件 schema（`docs/ARCHITECTURE.md` §7.1 约束 2、`docs/API-REFERENCE.md` §3.1） |
| 安全结论 | 因无提权写路径，原先「防止被滥用为提权代理」的请求文件校验要求不再需要；安全口径改为**程序不含任何特权写入入口**（`docs/QA-PLAN.md` §6.17 TC-SAFE-011） |
| 交付里程碑 | —（不实现；M5 仅交付便携模式的能力禁用与提示） |

### 3.2 `/internal:pending-cleanup`

| 项 | 内容 |
| --- | --- |
| 用途 | 重启后延迟删除的兜底执行器入口，由开机计划任务 `\rust-uninstaller\PendingDeleteCleanup`（`TASK_TRIGGER_BOOT`、`SYSTEM` 身份）调用（`docs/ARCHITECTURE.md` §9.3、§6.4；`docs/PRD.md` FR-05 规则 5、FR-10 规则 6） |
| 执行内容 | 读取 SQLite 队列中 `state IN ('queued','retried')` 的条目 → 逐条经策略网关复核（仍在保护白名单外、带 `session_id` 归属）→ 重解析点仅删链接本身 → **自底向上**删除空目录 → 每条写回执（`state`、`attempts`、`last_error`、`completed_at`） |
| 幂等 | 已不存在的目标记 `not-found` 视为成功（`docs/ARCHITECTURE.md` §9.3；`docs/DATA-MODEL.md` §7） |
| 模式限制 | 便携模式不创建该计划任务，并**拒绝**执行该内部参数（`docs/PRD.md` FR-14 规则 5、FR-12 规则 2；`docs/QA-PLAN.md` §6.15 TC-CLI-008）；便携模式下重启兜底降级为「下次登录后由本程序执行」 |
| 交付里程碑 | **M2 ~ M4**：队列与立即删除在 M2，兜底执行器与计划任务随 FR-05 规则 5 / FR-10 规则 6 落地（以 `docs/ROADMAP.md` 为准） |

---

## 4. 平台与运行模式差异

| 场景 | `/startup` | `/store_apps` | `/install` | `/install_log` | `/uninstall_service` |
| --- | --- | --- | --- | --- | --- |
| Win8 / 8.1 / 10 / 11（安装模式） | 可用 | 可用 | 可用（现代 ETW 提供者） | 可用 | 可用 |
| Win7（安装模式） | 可用（启停状态由本工具托管并明示） | **不可用**：提示「当前系统不支持 Microsoft Store Apps」 | 可用但降级为 `NT Kernel Logger` 独占会话；被占用即明示不可用 | 同 `/install` | 可用（若服务已安装） |
| 便携模式（任意系统） | 可用 | 依系统版本而定（Win7 同上不可用） | **不可用**：便携模式不建立追踪会话 | **不可用**（依赖 `/install`） | **不可用**：明确拒绝并说明原因 |
| 标准安装版拒绝 UAC | **进程不被创建**（Windows 不启动 `requireAdministrator` 清单的程序），无只读降级、无界面 | 同左 | 同左 | 同左 | 同左 |
| asInvoker 形态（非管理员组成员 / 策略禁止提权；便携模式见上一行） | 可用（只读视图，写操作禁用） | 可用（只读枚举） | **不可用**（建立会话需管理员） | 同左 | **不可用**（删除服务需管理员） |

**说明**：

- 渲染不可用时进入独立错误界面（不进入主界面），界面给出「使用 CLI 参数」建议（`docs/UI-UX-SPEC.md` §5.1）；该场景下 CLI 参数**不保证可用**——依赖 GUI 会话的参数（`/startup`、`/store_apps`）需要主窗口，是否提供无头行为以 M4 实现为准（`docs/ARCHITECTURE.md` §4.2 的 `main.rs` 说明含「无头分支」）。
- 上表「标准安装版拒绝 UAC」与「asInvoker 形态」是两种不同的失败面（**D5 方案 A**）：前者是 Windows 在创建进程前就阻断（无任何界面，需用户重新启动并同意 UAC）；后者是进程已启动但只读降级（`docs/ARCHITECTURE.md` §6.6、`docs/PRD.md` AC-13-2）。
- 便携模式的判据是「可执行文件同级存在 `portable.flag`，或同级存在 `data/` 且进程为 `asInvoker`」（`docs/ARCHITECTURE.md` §9.6）；两种形态的**参数集相同**，差异只体现在被禁用能力上。
- 上述判定以 `PlatformCapabilities` 的能力探测结果为准，**不以系统版本号字符串比较**（`docs/ARCHITECTURE.md` ADR-010、§15.5）。

---

## 5. 安全与审计

### 5.1 请求与参数校验

- CLI 参数只做分发，**不构成任何绕过策略网关的写路径**：所有删除、注册表写、服务操作必须经 `PolicyGateway.precheck` → `ProtectedOps`（`docs/ARCHITECTURE.md` §8「唯一写路径」）。
- **不存在单动作提权写入路径**：`/internal:apply-op` 按 D6 废除（§3.1），程序内没有「以更高权限写系统」的入口；便携模式下需管理员权限的动作直接禁用并提示改用标准安装版（`docs/ARCHITECTURE.md` ADR-006）。
- 未知参数与非法路径（`/install` 缺参数、路径不存在）一律**先校验后执行**，不产生半成品会话（`docs/PRD.md` FR-14 异常分支）。
- 路径校验含规范化与重解析点穿越防护（`docs/ARCHITECTURE.md` §8.3）；`pending-cleanup` 的每一条也**重新**过白名单，历史队列不构成豁免（§10.3）。

### 5.2 日志与脱敏

| 项 | 位置/规则 | 依据 |
| --- | --- | --- |
| 运行日志 | 安装模式 `%LOCALAPPDATA%\rust-uninstaller\logs\`；便携模式 `<exe_dir>\data\logs\` | `docs/ARCHITECTURE.md` §9.6 |
| 日志内容 | 结构化字段（`task`/`op`/`target`/`result`/`code`/`session`），按 `AppConfig.logging.level` 过滤（默认 Info） | §9.7 |
| 脱敏 | 命令行中 `password`、`passwd`、`pwd`、`token`、`secret`、`key`、`license`/`licence`、`serial` 等参数值 → `***`；用户名路径 → `%USER%`；不记录窗口标题 | §9.7；`docs/RISKS.md` R-12 |
| 追踪记录 | JSONL 原文 + SQLite 可查询副本；路径与值数据按同一脱敏规则处理 | `docs/DATA-MODEL.md` §4.4、§6.3 |
| 导出产物 | HTML/XML/CSV **不含**卸载命令明文与 `quiet_uninstall_command` | `docs/PRD.md` AC-08-1；`docs/DATA-MODEL.md` §4.4 |

> 脚本读取日志时须注意：日志含本机软件清单与路径信息（已脱敏用户名），分享前请评估（`docs/RISKS.md` R-12）。

### 5.3 备份、隔离区与失败处理

- **注册表备份**：删除键/值前以 `.reg` 导出到 `%LOCALAPPDATA%\rust-uninstaller\backups\<session_id>\<seq>-<sha256 前 8 位>.reg`；**备份失败即中止该分支删除**（`docs/ARCHITECTURE.md` §8.4、§15.4；`docs/PRD.md` FR-05 异常分支）。
- **隔离区**：可选（默认关闭），同卷优先 `MoveFileExW`，跨卷回退「复制 → 校验 → 删除」并记 Warn（`docs/ARCHITECTURE.md` §8.4）。命令行**没有**开关隔离区的参数；它由 `AppConfig` 的偏好设置控制（`docs/DATA-MODEL.md` §2.9）。
- **重启延迟删除**：仅文件级使用系统机制；目录走自有队列与 SYSTEM 兜底（§9.3），队列保留期与清理策略见 `docs/DATA-MODEL.md` §7。
- **写队列的并发**：GUI 与 SYSTEM 兜底任务可能同时打开同一 `cache.db`，因此 `busy_timeout = 5000`、写入一律在事务内、`INSERT OR REPLACE` 幂等（`docs/ARCHITECTURE.md` §9.6；`docs/DATA-MODEL.md` §6.1）。

### 5.4 合规边界

- **零遥测、无网络**：除用户显式触发的浏览器跳转（`Ctrl+W` / `Ctrl+G`）外不发生网络行为；单实例通信用命名管道，**无 TCP/UDP 监听与出站连接**（`docs/ARCHITECTURE.md` §1.2；`docs/QA-PLAN.md` §6.15 TC-CLI-007）。
- **无静默自动卸载**：PRD 明确「无人值守静默自动卸载」为非目标——CLI 只提供视图跳转、安装追踪与服务卸载，**不提供批量静默卸载开关**（`docs/PRD.md` §1.5）。

---

## 6. 与文档结构的对应关系

本章说明本文各节在其它文档中的对应位置，便于交叉核对：

| 本文 | 需求/设计依据 |
| --- | --- |
| §1 调用约定 | `docs/PRD.md` FR-14 规则 3、4、5；`docs/ARCHITECTURE.md` §4.2（`cli.rs`/`single_instance.rs`）、§10.1 |
| §2.3 `/install`、`/install_log` | `docs/PRD.md` FR-10 规则 1~5；`docs/ARCHITECTURE.md` §9.4、§10.4、§15.5 |
| §2.4 `/uninstall_service` | `docs/PRD.md` FR-10 规则 6、AC-10-4；`docs/ARCHITECTURE.md` §9.3、§9.6 |
| §3.1 `/internal:apply-op`（已废除） | `docs/ARCHITECTURE.md` §6.6、ADR-006；用户裁决 D6（便携零例外） |
| §3.2 `/internal:pending-cleanup` | `docs/ARCHITECTURE.md` §6.4、§9.3、§10.3；`docs/PRD.md` FR-05 规则 5 |
| §4 模式差异 | `docs/PRD.md` FR-12 规则 1、2、3；`docs/ARCHITECTURE.md` §9.6、§15.5 |
| §5 安全与审计 | `docs/ARCHITECTURE.md` §8、§9.7；`docs/RISKS.md` R-12 |

---

## 7. 回写规则与相关文档

**回写规则（M4/M5 落地时）**：

1. **退出码**：实现固化完整取值集合与数值映射后，回填 §1.3 表格与「退出码语义」列；**在回填前不得在任何文档或脚本中引用具体数值**。
2. **管道命名**：`single_instance.rs` 落地后，如管道名需公开（用于运维排障），回写 §1.4。
3. **内部参数 schema**：`/internal:apply-op` 已按 D6 废除（§3.1），无需回写任何请求/结果 schema；`/internal:pending-cleanup` 的队列条目字段随 `docs/DATA-MODEL.md` §2.8/§6.1 回写（仍不构成公开 CLI）。
4. **用法文案与 CLI i18n 域**：CLI 用法/错误文案的键与域前缀在 M4 落地时确定，并同步回写 `docs/ARCHITECTURE.md` §15.6（域前缀集合）与本节。
5. **里程碑变化**：以 `docs/ROADMAP.md` 为准；本文各命令的「里程碑」列随之更新，顺序为「先改 ROADMAP，再改本文」。

**相关文档**：

- 需求：`docs/PRD.md` FR-14（命令行与系统工具集成）、FR-10（Install Tracker）、FR-12（便携模式）、FR-13（权限与 UAC）
- 设计：`docs/ARCHITECTURE.md` §6.6（提权）、§9.3（延迟删除）、§9.4（ETW 追踪）、§10.4（追踪时序）、§15.6（错误码）
- 数据：`docs/DATA-MODEL.md` §2.7（`UninstallSession`）、§4.4（脱敏）、§6.3（追踪 JSONL）、§7（队列保留期）
- 界面：`docs/UI-UX-SPEC.md` §4.6（`trace-install-dialog`）、§5.1（状态矩阵）
- 使用：`docs/USER-GUIDE.md` §3.12（命令行概述）、`docs/EXAMPLES.md` §3~§4（命令行与脚本示例）
- 问答：`docs/FAQ.md`
- 质量：`docs/QA-PLAN.md` §6.15（TC-CLI-001~TC-CLI-009）
