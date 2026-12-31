# 用户指南（安装、配置与使用）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/USER-GUIDE.md` |
| 产品版本 | `0.1.0`（修订 2） |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 规划稿：依据 `docs/PRD.md` v0.1.0 与 `docs/UI-UX-SPEC.md` 编写，功能随 M1~M6 落地，最终行为以发布版本为准 |
| 目标读者 | 最终用户（桌面用户）、IT 管理员（批量与策略场景） |
| 责任人 | 许清楚（产品经理） |
| 依据文档 | `docs/PRD.md`、`docs/UI-UX-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/ROADMAP.md`、`docs/RISKS.md` |
| 关联文档 | `docs/FAQ.md`、`docs/CLI-REFERENCE.md`、`docs/ARCHITECTURE.md` |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0（修订 1） | 许清楚 | 初版：面向最终用户与 IT 管理员的安装、配置、使用、隐私与故障排查指南；全部条目依据 `docs/PRD.md`（FR-01~FR-14、NFR-01~NFR-08）、`docs/UI-UX-SPEC.md`（§1~§13）与 `docs/DATA-MODEL.md`（§2.9 AppConfig、§6 存储 schema）编写 |
| 2026-12-30 | v0.1.0（修订 2） | 许清楚 | 按 QA 完整性审计修正：§3 开头新增「3.0 五分钟快速上手」（3 步上手 + 四行去向索引）并同步目录；§3.12 统一退出码口径（仅约定 0=成功、非 0=失败；数值集合与映射由 M4 固化并回写 `docs/CLI-REFERENCE.md` §1.3，回填前脚本只判断 0 / 非 0）；版本与 build 不变 |
| 2026-12-30 | v0.1.0（修订 3） | 许清楚 | 按 D5~D8 裁决回写：§2.1 标准安装版拒绝 UAC 不启动、只读仅限 asInvoker 形态；§2.2 便携版零例外硬约束（不写 `HKCU`/`HKLM`、系统服务与计划任务，无提权子进程路径）；§2.5 重写权限与 UAC 说明并补只读功能清单与写操作拦截清单；§3.0/§3.4/§3.8/§4.4 默认勾选口径改为 `safe && !locked`；§5 故障排查同步；版本与 build 不变 |

> 说明：本仓库当前处于 **M1 首批落码**（已有三 crate 工作区与 `crates/uninstaller-core` 规则基座，**尚无 Rust 可执行产物**，B1~B4 链接受缺 Windows SDK 阻塞）。本文描述的是按需求与设计规格交付后的产品行为；界面元素的语义化 id（如 `app-list`、`wizard-review-tree`）用反引号标注，便于与 `docs/UI-UX-SPEC.md` §10 逐项对照。

---

## 目录

- [1. 系统要求与兼容性](#1-系统要求与兼容性)
  - [1.1 支持的 Windows 版本与架构](#11-支持的-windows-版本与架构)
  - [1.2 运行前提](#12-运行前提)
  - [1.3 Windows 7 特别说明](#13-windows-7-特别说明)
  - [1.4 明确不支持的环境](#14-明确不支持的环境)
- [2. 安装与配置](#2-安装与配置)
  - [2.1 标准安装版](#21-标准安装版)
  - [2.2 便携版](#22-便携版)
  - [2.3 数据与配置位置](#23-数据与配置位置)
  - [2.4 config.json 与配置项说明](#24-configjson-与配置项说明)
  - [2.5 权限与 UAC 说明](#25-权限与-uac-说明)
- [3. 使用指南](#3-使用指南)
  - [3.0 五分钟快速上手](#30-五分钟快速上手)
  - [3.1 主界面与四组分类](#31-主界面与四组分类)
  - [3.2 搜索、筛选与排序](#32-搜索筛选与排序)
  - [3.3 查看软件信息与快捷跳转](#33-查看软件信息与快捷跳转)
  - [3.4 卸载应用（卸载向导）](#34-卸载应用卸载向导)
  - [3.5 强制卸载](#35-强制卸载)
  - [3.6 批量操作](#36-批量操作)
  - [3.7 安装追踪](#37-安装追踪)
  - [3.8 启动项管理](#38-启动项管理)
  - [3.9 导出与日志](#39-导出与日志)
  - [3.10 外观与语言](#310-外观与语言)
  - [3.11 快捷键全表](#311-快捷键全表)
  - [3.12 命令行概述](#312-命令行概述)
- [4. 数据、隐私与安全](#4-数据隐私与安全)
- [5. 故障排查速查表](#5-故障排查速查表)
- [6. 相关文档](#6-相关文档)

---

## 1. 系统要求与兼容性

### 1.1 支持的 Windows 版本与架构

依据 `docs/PRD.md` NFR-02 兼容性矩阵：

| 操作系统 | x86 | x64 | ARM64 | 说明 |
| --- | --- | --- | --- | --- |
| Windows 11 | — | 支持 | 支持（x64 模拟） | 深色模式、Store/MSIX 完整支持 |
| Windows 10 | 支持 | 支持 | 支持（x64 模拟） | 主力目标平台 |
| Windows 8.1 / 8 | 支持 | 支持 | — | Store Apps 支持；部分现代 API 降级 |
| Windows 7（SP1） | 支持 | 支持 | — | ETW 退化为 `NT Kernel Logger` 独占会话；无 Store 分组；启动项禁用由本工具托管 |

- **架构说明**：Windows 11 ARM64 通过 x64 模拟运行；原生 ARM64 编译列为 P3 能力，不纳入 v1.0 交付范围（`docs/PRD.md` NFR-02、`docs/ROADMAP.md` 第 5 节）。
- **安装包粒度**：构建矩阵为 `{i686, x86_64} × {安装模式, 便携模式}`，即 x86 与 x64 各自提供安装版与便携版（`docs/ARCHITECTURE.md` §15.4）。

### 1.2 运行前提

- **无需额外运行时**：全栈 Rust + 原生 egui/eframe 绘制，不使用 WebView 或前端运行时，不依赖 .NET（`docs/PRD.md` §1.3、`docs/ARCHITECTURE.md` ADR-001）。
- **图形能力**：GUI 使用 glow（OpenGL）渲染后端，**需要 OpenGL ≥ 2.0**。无厂商显卡驱动、仅保留系统默认 GL 1.1 的环境或 RDP 远程会话可能无法创建渲染上下文；此时程序进入**独立错误界面**（不进入主界面）并给出「更新显卡驱动 / 改用本机会话 / 使用 CLI 参数」建议与「保存日志」，不会白屏或静默退出（`docs/PRD.md` NFR-02、`docs/UI-UX-SPEC.md` §5.1、`docs/RISKS.md` R-13）。
- **托盘能力（可选）**：托盘不可用的环境（如 Win7 未通过托盘验证、Shell 通知区不可用）不创建托盘图标与 `tray-menu`，关闭主窗口即退出，主窗口功能（含 Install & Trace 入口）不受影响（`docs/UI-UX-SPEC.md` §4.9、§5.1）。
- **权限**：标准安装版启动即请求管理员权限；便携版以最小权限运行（详见 [2.5 权限与 UAC 说明](#25-权限与-uac-说明)）。
- **磁盘与介质**：安装模式数据位于用户配置与本地数据目录；便携模式要求程序目录可写（只读介质为降级运行，见 [2.2](#22-便携版)）。

### 1.3 Windows 7 特别说明

Windows 7 SP1 可用，但与 Win8+ 存在四项系统级差异，界面会明确标注而非静默降级（`docs/PRD.md` NFR-02、FR-11 规则 3、`docs/ARCHITECTURE.md` §9.4、§9.5、§15.5）：

| 差异项 | Win8 / 8.1 / 10 / 11 | Windows 7 |
| --- | --- | --- |
| Microsoft Store Apps 分组 | 正常枚举 Appx/MSIX | 无该能力：`group-switcher` 不渲染 Store 组；用 `/store_apps` 强制进入时提示「当前系统不支持 Microsoft Store Apps」 |
| 启动项启用/禁用 | 与任务管理器「启动」页同源（`StartupApproved` 首字节 `0x02` 启用 / `0x03` 禁用） | 无 `StartupApproved` 机制：由本工具托管（记录到自有存储并把条目移入备份键），界面标注「此系统版本无系统级启停，禁用由本工具托管」，**不承诺与任务管理器一致** |
| 安装追踪（ETW） | 使用 `Microsoft-Windows-Kernel-File` / `Microsoft-Windows-Kernel-Registry` 实时会话 | 退化为 `NT Kernel Logger` **独占会话**：若已被其他工具（如进程监视器）占用，直接提示「当前系统上追踪不可用（会话被占用）」，不做「看似成功」的静默降级 |
| 图形与托盘 | OpenGL ≥ 2.0 即可 | 部分环境仅有系统默认 GL 1.1 或为 RDP 会话：启动期检测并按 §1.2 的独立错误界面给出原因；托盘能力待实机验证，不可用时降级为「无托盘，仅主窗口」 |

> 另：Win7 无暗色模式，主题「跟随系统」自动使用明色主题（`docs/UI-UX-SPEC.md` §7.1）。

### 1.4 明确不支持的环境

- Windows XP / Windows Vista。
- macOS、Linux（架构预留平台抽象接口，但本版本不交付非 Windows 实现）。

依据：`docs/PRD.md` §1.5「非目标」与 NFR-02；`docs/ROADMAP.md` 第 5 节裁剪策略第一级。

---

## 2. 安装与配置

### 2.1 标准安装版

**安装来源与产物**

| 组件 | 说明 | 依据 |
| --- | --- | --- |
| 安装包 | 由 Inno Setup 安装包脚本（`installer/installer.iss`）生成；安装到 `Program Files` | `docs/ARCHITECTURE.md` §12、§4.2 |
| 快捷方式 | 开始菜单与桌面快捷方式 | `docs/ARCHITECTURE.md` §12 |
| 卸载入口 | 安装时写入卸载信息键，可在 Windows「应用/功能」或控制面板中卸载本工具 | `docs/ARCHITECTURE.md` §12 |
| 可选：资源管理器右键「Install & Trace」 | 安装时可选注册的 Shell 扩展入口 | `docs/ARCHITECTURE.md` §12、`docs/PRD.md` FR-10 规则 3 |
| 可选：追踪服务与 `RemoveService.cmd` | 可选用户态追踪服务（非追踪必需）；安装时在程序目录生成 `RemoveService.cmd` | `docs/PRD.md` FR-10 规则 6、FR-12 规则 3 |
| 重启兜底计划任务 | `\rust-uninstaller\PendingDeleteCleanup`（开机触发、`SYSTEM` 身份，调用内部参数 `/internal:pending-cleanup`），仅标准安装模式创建 | `docs/PRD.md` FR-10 规则 6、FR-05 规则 5；`docs/ARCHITECTURE.md` §9.3 |

**首次启动与 UAC**

1. 运行安装后的程序。应用清单声明 `requireAdministrator`，系统会弹出 UAC 提权确认（`docs/PRD.md` FR-13 规则 1、AC-13-1）。
2. 同意提权 → 进入完整功能（卸载、清理、启动项修改、安装追踪可用）。
3. 拒绝提权 → **Windows 不启动进程**，程序不会进入只读模式（标准安装版拒绝 UAC 的口径与 QA B1/TC-PERM-001 一致；`docs/PRD.md` Q-11）。如需只读浏览，请使用便携版、以非管理员组登录或处于策略禁止提权的 asInvoker 形态（见 [2.5](#25-权限与-uac-说明)）。
4. 以 `asInvoker` 形态启动且权限不足时，`permission-banner` 常驻并列出只读能力清单与写操作拦截清单；点击横幅「以管理员身份重新启动」可重新按标准安装版提权启动；若策略禁止或再次被拒绝，横幅追加一行原因，不弹模态、不循环提权（`docs/UI-UX-SPEC.md` §4.10）。

**升级**

- 版本号与 build 可在状态栏页脚 `app-version-footer`（`V0.1.0· build 2612301639`）与「帮助 → 关于」查看。
- 运行新版本安装包覆盖安装即可；**配置与数据不在安装目录内**（安装模式位于 `%APPDATA%` 与 `%LOCALAPPDATA%`，见 [2.3](#23-数据与配置位置)），因此升级不会搬移或清除已有配置、日志与延迟删除队列。
- 发布说明中会列出该版本的已知降级项与行为变更；跨版本升级/降级的详细兼容策略以发布版本说明为准（当前架构文档仅定义安装包形态，见 `docs/ARCHITECTURE.md` §12）。

**卸载本工具自身**

1. 先卸载可选追踪服务与计划任务：运行程序目录下的 `RemoveService.cmd`，或在命令行执行 `rust-uninstaller.exe /uninstall_service`（两者等效；重复执行保持幂等，服务不存在时提示「服务不存在」并正常返回——`docs/PRD.md` FR-10 规则 6、AC-10-4、FR-12 规则 3、AC-14-4）。
2. 在 Windows「应用/功能」中卸载 rust-uninstaller。卸载程序会清理本工具创建的计划任务（含 `PendingDeleteCleanup`）（`docs/ARCHITECTURE.md` §12）。
3. 如需彻底清除个人配置与数据，手工删除 `%APPDATA%\rust-uninstaller` 与 `%LOCALAPPDATA%\rust-uninstaller`（目录内容见 [2.3](#23-数据与配置位置)）。

> 注意：卸载本工具**不会**恢复你此前用本工具删除的第三方软件，也不会自动回滚注册表备份（备份文件保留在 `%LOCALAPPDATA%\rust-uninstaller\backups\` 下，删除数据目录前请先确认是否还需要这些 `.reg` 备份）。

### 2.2 便携版

- **形态**：zip 压缩包，解压即用；压缩包内包含可执行文件、`portable.flag` 与 `README.txt`（`docs/ARCHITECTURE.md` §12）。
- **便携模式判定**：可执行文件同级存在 `portable.flag`，或同级存在 `data\` 目录且进程以最小权限（`asInvoker`）运行（`docs/ARCHITECTURE.md` §9.6）。**请勿删除 `portable.flag`**，否则程序会按安装模式运行并尝试写入 `%APPDATA%`。
- **数据位置**：全部在程序旁的 `data\` 目录（`config.json`、`cache.db`、`logs\`、`icons\`、`trace\` 等，见 [2.3](#23-数据与配置位置)），全部使用相对路径，因此**更换盘符后偏好仍保留**（`docs/PRD.md` AC-12-2）。
- **不写系统（零例外硬约束）**：主进程与任何子进程均不写 `HKCU`/`HKLM`、不安装/创建系统服务与计划任务、不安装/启动追踪服务、不注册资源管理器右键扩展、不创建 `PendingDeleteCleanup` 计划任务；界面底部 `portable-status-bar` 常驻提示「便携模式 · 数据目录 <exe>\data · 不写入系统注册表」（`docs/PRD.md` FR-12 规则 1、2，AC-12-1；`docs/UI-UX-SPEC.md` §2）。
- **被禁用的入口**：资源管理器右键「Install & Trace」、安装追踪会话、`/uninstall_service` 等服务相关动作，以及全部需管理员权限的动作（写 HKLM、删除系统目录/受保护目录、服务/驱动操作、Win7 托管启动项禁用）在便携模式下禁用并提示改用标准安装版；不引入 `/internal:apply-op` 系统提权写入路径（`docs/PRD.md` FR-12 规则 2、Q-12，AC-12-3）。
- **重启延迟删除的差异**：便携模式没有开机计划任务，重启后的兜底降级为「下次登录后由本程序执行」，`pending-delete-panel` 会明示「不承诺重启即完成」（`docs/PRD.md` FR-12 规则 2；`docs/UI-UX-SPEC.md` §4.4）。
- **只读介质**（如写保护 U 盘、只读光盘）：程序可启动，但降级为只读运行——`portable-status-bar` 显示「只读运行：设置变更不会保存」，配置变更仅在内存生效并在退出时提示未保存；不崩溃（`docs/PRD.md` FR-12 规则 4、AC-12-4；`docs/UI-UX-SPEC.md` §5.1）。
- **需要管理员权限的动作**：便携版主进程与任何子进程均不请求管理员权限，亦不通过提权子进程写系统；需管理员权限的动作在便携模式下禁用并提示改用标准安装版（见 [2.5](#25-权限与-uac-说明)）。

> 注意：便携模式下所有动作只影响程序目录 `data\` 内的用户级区域；写 `Program Files`、`HKLM`、系统服务、Win7 托管启动项等请改用标准安装版。

### 2.3 数据与配置位置

数据根：安装模式 `%LOCALAPPDATA%\rust-uninstaller\`（其中 `config.json` 位于 `%APPDATA%\rust-uninstaller\`）；便携模式 `<exe_dir>\data\`。以下为该数据根下的相对路径（`docs/DATA-MODEL.md` §6；`docs/ARCHITECTURE.md` §9.6）：

| 路径 | 安装模式 | 便携模式 | 内容 | 保留策略 |
| --- | --- | --- | --- | --- |
| `config.json` | `%APPDATA%\rust-uninstaller\config.json` | `<exe_dir>\data\config.json` | 全部设置（见 [2.4](#24-configjson-与配置项说明)） | 长期；损坏副本 `config.corrupt.<ts>.json` 保留最近 3 份 |
| `cache.db`（含 `-wal` / `-shm`） | `%LOCALAPPDATA%\rust-uninstaller\cache.db` | `<exe_dir>\data\cache.db` | 扫描缓存、启动项缓存、追踪会话与记录、卸载会话与日志条目、延迟删除队列 | 应用缓存 7 天或来源指纹变化即重扫；会话类按各自上限滚动（见下） |
| `logs\session-<ts>.log` | 同数据根 | 同数据根（便携） | 运行日志（结构化文本，UTF-8） | 最近 `logging.retention_sessions`（默认 10）个会话 |
| `logs\crash-<ts>.log` | 同上 | 同上 | 崩溃日志 | 最近 10 个 |
| `icons\<hash>_<size>.png` | 同上 | 同上 | 图标磁盘缓存（32px / 48px 两档） | 30 天未引用即回收，总容量上限 50MB |
| `backups\<session>\<seq>-<hash>.reg` | 同上 | 同上 | 删除注册表分支前的 `.reg` 备份 | 最近 10 个会话目录 |
| `quarantine\<session>\` | 同上 | 同上 | 可选隔离区（默认关闭） | 7 天或第 11 份会话时清理，清理前记 Info 日志 |
| `trace\<session_id>.jsonl` | 同上 | 同上 | 安装追踪明细（JSONL 追加写） | 最近 `tracing.keep_sessions`（默认 20）个会话 |
| `exports\` | 同上 | 同上 | 默认导出目录（可在 `export-dialog` 改） | 由用户管理，程序不自动删除 |

> 配置损坏：`config.json` 解析失败时，程序把原文件重命名为 `config.corrupt.<ts>.json`，写入默认配置并记 Warn 日志，不静默覆盖原文件（`docs/ARCHITECTURE.md` §9.6、`docs/DATA-MODEL.md` §2.9）。自定义排除列表是唯一允许保存用户输入的绝对路径的字段，系统路径（日志、缓存、备份、隔离区）一律由运行时按数据根计算，不写入配置文件（`docs/DATA-MODEL.md` §2.9）。

### 2.4 config.json 与配置项说明

配置为 UTF-8 无 BOM、缩进 2 空格的 JSON；字段与默认值逐项见 `docs/DATA-MODEL.md` §2.9（`AppConfig`）与 §6.2（默认值示例），界面入口为 `preferences-dialog`（F9）。

| 分组 | 字段 | 默认值 | 说明 | 依据 |
| --- | --- | --- | --- | --- |
| 外观 | `language` | 首次启动跟随系统语言（`zh-CN`/`zh-Hant`/`en`，落盘后固定） | 三语言切换即时生效；非法枚举值回退 `zh-CN` 并记 Warn | FR-09 规则 1、3、5 |
| 外观 | `theme` | `system` | `light` / `dark` / `system`；Win7 无暗色 → 跟随系统退回明色 | FR-09 规则 4 |
| 外观 | `toolbar_position` | `top` | `top` / `bottom` / `side`；窄窗口（<960px）仅视觉回落为「上」，不改写配置值 | FR-09 规则 4；`docs/UI-UX-SPEC.md` §1.3 |
| 外观 | `show_secondary_toolbar` | `true` | 是否显示次级工具栏 `app-list-toolbar` | `docs/UI-UX-SPEC.md` §1.3 |
| 外观 | `ui.row_height` | `40.0` | 列表行高（最小 32、最大 56；宽松 48 / 标准 40 / 紧凑 32） | `docs/UI-UX-SPEC.md` §2、§7.5 |
| 外观 | `ui.show_estimated_marker` | `true` | 估算大小以 `≈` 前缀标记 | FR-01 规则 4 |
| 外观 | `ui.confirm_on_exit` | `false` | 关闭窗口是否需要确认（Alt+F4） | `docs/UI-UX-SPEC.md` §6 |
| 列表 | `sorting` | `name` / `ascending` | 排序字段（name / size / install_date / update_date）与方向 | FR-02 规则 3 |
| 列表 | `columns` | `name_px 320`、`size_px 110`、`installed_px 130`、`traced_px 72` | 列宽持久化（仅存像素宽度，排序状态只在 `sorting` 维护） | FR-02 规则 3；`docs/DATA-MODEL.md` §6.2 |
| 列表 | `window` | `1180×720`、`detail_panel_px 300` | 窗口尺寸、最大化状态与详情面板宽度 | `docs/DATA-MODEL.md` §6.2 |
| 操作 | `timeouts.uninstaller_secs` | `600`（可设 60~3600） | 自带卸载器超时秒数 | FR-04 规则 2 |
| 操作 | `timeouts.trace_secs` | `1800` | 追踪会话超时秒数 | `docs/DATA-MODEL.md` §2.9 |
| 操作 | `timeouts.size_estimate_ms` | `2000` | 单次大小估算的时间预算 | FR-01 规则 4 |
| 操作 | `cleanup.backup_registry` | `true` | 删除注册表分支前导出 `.reg` 备份（备份失败即中止该分支删除） | FR-05 规则 6、异常分支 |
| 操作 | `cleanup.confirm_critical_typing` | `true` | 勾选 `critical` 项需输入应用名/服务名精确匹配；关闭则降为等级 2 确认 | NFR-04 |
| 操作 | `cleanup.quarantine_files` | `false` | 可选隔离区：删除前把文本类/小文件（≤8MB）移入会话隔离目录 | FR-05 规则 7、AC-05-5 |
| 扫描 | `scan.include_store` | `true` | 是否扫描 Microsoft Store Apps 分组（变更后下次刷新生效） | `docs/DATA-MODEL.md` §2.9；`docs/UI-UX-SPEC.md` §4.8 |
| 扫描 | `scan.recent_install_days` | `30` | 「最近安装」标记与筛选的天数窗口 | FR-01 规则 6、FR-02 规则 4 |
| 扫描 | `scan.size_depth_limit` / `scan.size_entry_limit` | `8` / `50000` | 大小估算的遍历深度与条目上限，超限即标记为「估算」或不可用 | FR-01 规则 4 |
| 日志 | `logging.level` | `info` | `error` / `warn` / `info` / `debug`，切换即时生效 | FR-08 规则 4、AC-08-4 |
| 日志 | `logging.retention_sessions` | `10` | 保留的日志会话数 | NFR-07 |
| 排除列表 | `exclusions.paths` / `publishers` / `key_patterns` | `[]` | 用户自定义排除项；命中项标 `locked`，不可默认勾选；内置白名单不可解除 | FR-05 规则 4、AC-05-3 |
| 网络 | `network.browser_jumps_enabled` | `true` | 是否允许 Ctrl+W / Ctrl+G 打开浏览器；关闭后快捷键提示「已在设置中禁用」 | NFR-04；`docs/UI-UX-SPEC.md` §3.1 |
| 追踪 | `tracing.enabled` | `true` | 安装追踪总开关（便携模式整体禁用并说明） | FR-10；`docs/UI-UX-SPEC.md` §4.8 |
| 追踪 | `tracing.prefer_driver_enhancement` | `false` | 优先使用内核驱动增强（P3 条件能力；驱动不可用时该项禁用并说明） | FR-10 规则 2 |
| 追踪 | `tracing.keep_sessions` | `20` | 保留的追踪会话数（超出按时间删除） | `docs/DATA-MODEL.md` §7 |
| 遥测 | `telemetry.enabled` | `false` | **恒为 false，不可开启**（不采集、不上传任何遥测） | NFR-08 |
| 内部 | `schema_version` | `1` | 配置 schema 版本；低于当前值触发迁移 | `docs/DATA-MODEL.md` §2.9 |
| 内部 | `auto.single_instance` | `true` | 单实例互斥与参数转发（程序内部使用） | FR-14 规则 4 |

> 单项越界（如卸载器超时不在 60~3600 秒内）时 `preferences-dialog` 禁用保存并提示合法范围（`docs/UI-UX-SPEC.md` §4.8）。

### 2.5 权限与 UAC 说明

| 形态 | 应用清单 | 运行权限 | 管理员动作如何执行 |
| --- | --- | --- | --- |
| 标准安装版 | `requireAdministrator` | 启动即提权，长期以管理员身份运行 | 直接执行；拒绝 UAC 时 Windows 不启动进程，不进入只读模式 |
| 便携版 | `asInvoker` | 以最小权限运行，仅读写程序目录 `data\` | 主进程与任何子进程均不写 `HKCU`/`HKLM`、系统服务与计划任务；需管理员权限的动作禁用并提示改用标准安装版 |

**asInvoker 形态的只读降级**（便携版、非管理员组登录、策略禁止提权；`docs/PRD.md` FR-13 规则 3、AC-13-2、Q-11）：

- **只读功能清单**（100% 可用）：浏览、搜索、排序、详情与跳转（注册表跳转除外）、HTML 导出。
- **写操作拦截清单**（100% 拦截并给出明确提示与原因）：卸载、残留清理、强制删除、批量操作、启动项启停/增删、安装追踪、服务/计划任务与 HKLM/受保护目录写入、注册表跳转。
- `permission-banner` 常驻列出受限能力；点击「以管理员身份重新启动」后若策略禁止或再次被拒绝，横幅追加一行原因，不弹模态、不循环提权（`docs/UI-UX-SPEC.md` §4.10）。

- 安装版与便携版是**两条构建配置**（两个 cargo feature 嵌入不同应用清单），程序**不做运行期降权**（`docs/PRD.md` FR-13 规则 5、Q-09；`docs/ARCHITECTURE.md` §6.6）。
- 便携零例外：便携版不通过 `/internal:apply-op` 等提权子进程写系统；需管理员权限的动作在便携模式下禁用并提示改用标准安装版（`docs/PRD.md` FR-12 规则 1/2、FR-13 规则 2、Q-12）。
- `/internal:apply-op`、`/internal:pending-cleanup` 属于**内部参数**，仅供程序自身与计划任务调用，不是面向用户的 CLI，不会出现在帮助与界面中（`docs/PRD.md` FR-14 规则 5）。
- 权限错误统一呈现为「操作 + 受影响对象 + 错误码 + 建议动作」，绝不静默失败（`docs/PRD.md` FR-13 规则 4、AC-13-3）。

---

## 3. 使用指南

> 界面元素以语义化 id 标注（如 `app-list`），与 `docs/UI-UX-SPEC.md` §10 清单一致。所有危险动作都遵循同一套确认阶梯：等级 1 单按钮确认、等级 2 需勾选「我已了解风险」、等级 3 需输入应用名或服务名精确匹配；命中内置白名单的项为禁止级，不可勾选（NFR-04、`docs/UI-UX-SPEC.md` §5.2）。

### 3.0 五分钟快速上手

**只需三步，就能完成一次常规卸载**

1. **打开程序，等列表出结果**：启动后默认进入 Uninstaller 主视图（`app-shell`），列表为去重合并后的条目；底部 `group-switcher` 可在 `Apps` / `System` / `Hidden` / `Microsoft Store Apps` 四组间切换（Win8+ 才有 Store 组）。
2. **找到目标应用**：在 `search-box` 输入名称或发布者关键字（输入即过滤，无需回车），按 **Esc** 清空；选中后右侧 `app-detail-panel` 显示版本、发布者、安装路径与来源键。
3. **选中并按 Enter 打开卸载向导**：在 `wizard-review-tree` 逐项复核残留（**默认勾选集合严格等于 `safe && !locked`**），点「清理所选」；完成页给出成功 / 失败 / 跳过 / 需重启摘要与「查看日志」。

**接下来你可能想做**

| 目的 | 去这里 |
| --- | --- |
| 彻底移除一个应用及其残留 | [3.4 卸载应用（卸载向导）](#34-卸载应用卸载向导) |
| 卸载器缺失、报错或卡死的顽固应用 | [3.5 强制卸载](#35-强制卸载) |
| 一次处理多个 Microsoft Store 应用 | [3.6 批量操作](#36-批量操作) |
| 安装前先记录改动，卸载时清得更准 | [3.7 安装追踪](#37-安装追踪) |

**动手前请记住**

- 默认勾选集合严格等于 `safe && !locked`；`caution` / `critical` 需二次确认（`critical` 需输入名称），受保护发布者与用户排除通过 `locked` 置位、不可勾选（详见 [4.4 误删保护](#44-误删保护)）。
- 注册表分支删除前会自动生成 `.reg` 备份，路径见 [4.3 备份、隔离区与恢复](#43-备份隔离区与恢复)；误删后可按 FAQ Q-21 的方式恢复。
- 标准安装版拒绝 UAC 时 Windows 不启动进程；asInvoker 形态（便携版、非管理员组登录、策略禁止提权）下进入只读模式，只读清单与写操作拦截清单见 [2.5 权限与 UAC 说明](#25-权限与-uac-说明)。

### 3.1 主界面与四组分类

**适用场景**：查看本机已安装的软件全集，并按来源分组浏览。

**操作步骤**

1. 启动程序，默认进入 Uninstaller 主视图（`app-shell`）；按 Ctrl+Tab 切换到 Startup 视图（启动项管理）。
2. 在底部 `group-switcher` 切换四组：`Apps`（桌面应用）、`System`（系统更新与组件）、`Hidden`（隐藏项）、`Microsoft Store Apps`（Win8+）。
3. 在 `app-list` 中选择一行，右侧 `app-detail-panel` 显示该应用详情；拖拽分隔条可调整详情面板宽度。
4. 需要刷新时按 F5 全量重扫；安装追踪结束或卸载完成后列表按受影响条目局部刷新，不重绘全表。

**预期结果**

- 列表列：`Program Name`（图标 + 名称）、`Size`、`Installed On`、`Traced`；拖动 `sort-header` 列边界可调列宽并持久化。
- 状态栏显示「共 N 项 · 已选 M 项 · 合计大小 · 估算项数」，右端 `app-version-footer` 显示 `V0.1.0· build 2612301639`。
- 四组计数之和等于**去重后**的条目总数：同一应用若同时登记在 64 位视图与 `Wow6432Node` 视图，只显示 1 行并在详情展示多个来源键（`docs/PRD.md` AC-01-2）。

**注意事项**

- 首次启动（无 `apps_cache`）首屏允许放宽至 ≤8s 并显示扫描进度；缓存命中时首屏 ≤2s；大小估算与图标提取在后台异步执行，不阻塞列表操作（NFR-01、AC-01-1）。
- 大小带 `≈` 前缀表示**估算值**（来自目录遍历或 `EstimatedSize`）；显示 `—` 表示不可用（目录不存在、无权限等，属正常降级）。
- 最近 30 天内安装的条目带「最近安装」高亮标记；`Hidden` 组条目带锁形图标。
- 便携模式下底部常驻 `portable-status-bar`；只读介质时提示「只读运行：设置变更不会保存」。
- 权限受限或拒绝 UAC 时顶部出现 `permission-banner`（见 [2.5](#25-权限与-uac-说明)）。

### 3.2 搜索、筛选与排序

**适用场景**：在数百到上万条软件中定位目标，或只看有追踪数据/最近安装的条目。

**操作步骤**

1. 在 `search-box` 输入关键字（输入即过滤，无需回车）：匹配名称、发布者与安装路径，不区分大小写，支持子序列匹配（如 `vscode` 命中 `Visual Studio Code`）。
2. 按 **Esc** 清空搜索框并恢复当前分组的完整列表。
3. 用 `filter-bar` 的三个筛选：全部（默认）、`Traced`（存在安装追踪数据）、最近安装。
4. 点击 `sort-header` 的列标题切换升序/降序（名称、大小、安装日期），拖动列边界调整列宽。

**预期结果**

- 输入变更后 ≤100ms 呈现结果；无匹配时显示「未找到匹配项」与「清空搜索」按钮。
- 排序字段、方向与列宽在重启后保持（写入 `AppConfig.sorting` / `columns`）。

**注意事项**

- 输入超过 256 字符会被截断并提示。
- 切换分组时保留搜索词与排序；Esc 的优先级为「关闭对话框 > 清空搜索框 > 清除多选」（`docs/UI-UX-SPEC.md` §6）。
- 快捷键（Ctrl+R/E/W/G、Shift+Del）仅在列表或详情获得焦点时生效，`search-box` 聚焦时文本输入优先（FR-03 规则 6）。

### 3.3 查看软件信息与快捷跳转

**适用场景**：核验软件版本、发布者、安装路径与来源键，快速跳到注册表或安装目录。

**操作步骤**

1. 在 `app-list` 选中一行，查看 `app-detail-panel`：版本（`app-version`）、发布者、安装路径、安装/更新日期、大小（估算标记）、分组、来源键（`app-source-key`）、`Traced` 状态、卸载命令（脱敏预览）。
2. 按快捷键跳转：
   - **Ctrl+R**：打开注册表编辑器并定位到该条目的卸载键；定位失败时自动降级为**复制来源键**并在界面提示。
   - **Ctrl+E**：在资源管理器中打开安装目录。
   - **Ctrl+W**：用默认浏览器打开官网（仅 `http/https`）。
   - **Ctrl+G**：用默认浏览器以应用名称执行 Google 搜索。
3. 也可通过右键菜单复制名称、复制来源键或对所选导出。

**预期结果**

- 每个快捷键都有成功或失败反馈（`docs/PRD.md` AC-03-1）；Ctrl+R 定位失败不弹错误框阻断操作，而是降级为复制来源键并提示。
- 无官网 URL 时 Ctrl+W 不可用并提示；URL 协议非 `http/https` 时被拦截并记 Warn 日志。

**注意事项**

- 只读模式下注册表跳转不可用（`docs/UI-UX-SPEC.md` §4.10）。
- 在偏好设置关闭 `network.browser_jumps_enabled` 后，Ctrl+W / Ctrl+G 提示「已在设置中禁用」。
- 详情中的卸载命令是**脱敏预览**，完整命令不会出现在任何导出文件中（FR-08 规则 1、`docs/DATA-MODEL.md` §4.4）。

### 3.4 卸载应用（卸载向导）

**适用场景**：常规卸载单个应用，希望同时清理其残留文件与注册表项。

**操作步骤**

1. 选中目标应用，按 **Enter**（或右键「卸载」）打开 `uninstall-wizard`（模态，含 `wizard-progress`）：① 确认目标 → ② 进程检测 → ③ 运行卸载器 → ④ 残留扫描 → ⑤ 复核清理 → ⑥ 完成。
2. **① 确认目标**：核对名称、版本、发布者、安装路径与大小。`Hidden` 分组条目会额外显示红色警示（属于等级 2 确认）。
3. **② 进程检测**：若目标正在运行，界面列出占用进程（名称、PID、路径），选择「终止并继续 / 跳过相关项 / 取消」。系统保护进程不可终止（按钮禁用并说明）。
4. **③ 运行卸载器**：显示进度、已运行时长与剩余倒计时（默认 600 秒，可在偏好设置调整）。超时后弹出三选项：**继续等待 / 终止卸载器 / 转为强制删除**。条目没有卸载命令时本步自动跳过并提示。
5. **④ 残留扫描**：分「追踪数据 / 启发式」两阶段推进，可取消；扫描期间「下一步」禁用。
6. **⑤ 复核清理**：在 `wizard-review-tree` 中逐项核对，每组标题形如 `File System (N items)` / `Registry (N items)`；每项带 `risk-badge`（safe / caution / critical，文本 + 颜色）、来源、路径或键、大小与勾选框。可用「全选 safe」「全不选」，需要留档时点「导出 XML…」。
7. 点击「清理所选」执行删除；完成页显示成功/失败/跳过/需重启摘要，并给出「查看日志」。
8. 有被占用文件或目录时，向导会给出 `pending-delete-panel` 行内版与「Reboot now」（重启按钮需二次确认，不会强制重启）。

**预期结果**

- **默认勾选集合严格等于 `safe && !locked`**；`caution` 与 `critical` 默认不勾选，受保护发布者与用户排除通过 `locked` 置位（`docs/PRD.md` AC-05-2）。
- 取消勾选的条目**绝不删除**，并在日志中记 `skipped-by-user`（AC-04-1、AC-05-4）。
- 注册表分支在删除前导出 `.reg` 备份，备份路径写入日志；备份失败则中止该分支删除。
- 占用项按类型分流：文件登记 Windows 重启删除机制，目录进入自有延迟删除队列，重启后由兜底任务自底向上删除空目录树并写回执，下次启动在 `pending-delete-panel` 展示未完成项（AC-05-4）。

**注意事项**

- 勾选 `caution` → 出现「该项为谨慎等级，可能影响其他软件」确认；勾选 `critical` → 需在对话框中**输入应用名**精确匹配（`cleanup.confirm_critical_typing` 关闭时降为等级 2）。
- 命中内置白名单或你排除列表的项标 `locked`：勾选框禁用，仅说明原因，不可默认勾选（AC-05-3）。
- 开隔离区（默认关闭）时，删除前的文本类/小文件（≤8MB）会先移入会话隔离目录，可在删除后 7 天或最近 10 份会话内人工取回（FR-05 规则 7、AC-05-5）。
- 若目标命中 `rule.forced-only.microsoft-edge`（Edge 及附属应用，见 [3.5](#35-强制卸载)），向导不提供普通卸载入口，直接走强制删除流程。
- 若该应用有 Install Tracker 追踪数据，复核清单以**追踪残留**为主体并与启发式结果合并去重（FR-04 规则 5）。

### 3.5 强制卸载

**适用场景**：自带卸载器缺失、报错、卡住或不支持（例如 Edge 类条目、已损坏的安装）。

**操作步骤**

1. 选中应用按 **Shift+Del**（或右键「强制删除」/菜单「操作 → 强制删除所选」），打开 `force-removal-dialog`。
2. 先确认提示：「将跳过软件自带卸载程序，直接删除所选内容」。
3. 在复核清单中核对分组：`Services & Drivers`、`COM & Shell Extensions`、`File Associations`、`Shortcuts`、`Scheduled Tasks`，以及文件与注册表残留；服务项展开显示原启动类型、运行状态与依赖项。
4. 按与向导相同的风险规则勾选，并点击执行删除。

**预期结果**

- **不调用任何 `UninstallString`**（AC-06-1）；清单覆盖服务/驱动、文件关联、COM 与外壳扩展、快捷方式与文件/注册表残留（AC-06-2）。
- 取消快捷方式固定的 unpin 尝试排在**所有文件删除之前**执行，成功或失败均写日志（失败记 Warn 且继续删除）（AC-06-3）。
- 所有 `critical` 项默认不勾选，勾选时需二次确认（AC-06-4）。

**注意事项**

- unpin 为 **best-effort**：依赖未公开接口，Win10+ 的任务栏固定项没有公开 API，本工具**不会**改写任务栏固定区注册表（避免破坏你已固定的项）（FR-06 规则 3）。
- 服务正在运行时提示停止并等待，失败则标记需重启处理；涉及驱动或系统级 COM 的项按 `critical` 处理。
- **Edge 及其附属应用**仅提供强制卸载入口，识别规则固化为 `rule.forced-only.microsoft-edge`：发布者为 `Microsoft Corporation` 且名称匹配 `Microsoft Edge*`（含 `Microsoft Edge WebView2 Runtime`）。这是为了避免任意名字含 "Edge" 的第三方软件被误判（FR-04 规则 6、FR-06 规则 5）。

### 3.6 批量操作

**适用场景**：一次处理多个应用或启动项，减少重复确认。

**操作步骤**

1. 在 `app-list` 或 `startup-list` 中多选：**Ctrl 点选**不连续项、**Shift+方向键**连续选择、**Ctrl+A** 全选当前分组。选中数量同时显示在状态栏与 `batch-action-bar`。
2. 在 `batch-action-bar` 选择一种批量操作：
   - `Batch Uninstall`：仅当所选**全部为 Microsoft Store Apps** 时可用。
   - `Batch Force Removal`：所选 ≥1 即可用，会合并全部目标的残留清单供**一次**复核。
   - `Batch Remove Entries`：所选 ≥1 即可用，**只从列表移除条目，不删除磁盘文件与注册表**。
3. 阅读确认文案后执行；`batch-progress` 显示「已完成 x / 总数 N」、当前目标名与取消按钮。
4. 结束时查看成功/失败/跳过数量汇总；失败项可导出日志。

**预期结果**

- `Batch Force Removal` 产生**单一合并去重**的复核清单，总条目数等于去重后集合大小（AC-07-2）。
- `Batch Remove Entries` 执行前后目标磁盘文件与注册表键**无变化**（AC-07-3）。
- 批量执行严格串行；取消后「当前目标完成后停止」，已完成部分保留日志（AC-07-4）。

**注意事项**

- `Batch Uninstall` 仅对 Microsoft Store Apps 开放（与参考产品 v3.8.2 一致）；所选含非 Store 项时该按钮禁用并说明原因（FR-07 规则 2）。
- 批量清单中含仅支持强制卸载的条目（如 Edge）时会自动分流到强制删除流程并记录。
- `Batch Remove Entries` 只影响本产品的列表显示与自定义排除记录，确认文案会以粗体标明「不会删除磁盘文件或注册表」（FR-07 规则 4）。

### 3.7 安装追踪

**适用场景**：在安装前开始追踪，安装结束后获得高置信度的文件与注册表改动清单，供日后卸载时精确清理。

**操作步骤（三种入口）**

1. **资源管理器右键「Install & Trace」**（安装版并注册了右键扩展；便携模式禁用并说明原因）。
2. **主窗口**：「操作 → Install & Trace…」打开 `trace-install-dialog`。
3. **系统托盘** `tray-menu` 的「Install & Trace…」。
4. 在 `trace-install-dialog` 中选择要运行的安装程序（必填），可选填安装日志（作为归属参考），点击「开始安装并追踪」。
5. 安装过程中对话框状态区显示：追踪会话 ID、所用提供者（ETW 现代会话 / `NT Kernel Logger`）、是否降级、已记录事件数、当前进程树。
6. 安装结束后停止追踪，程序按进程根路径、安装目录与新增卸载键匹配应用，写回关联并在列表显示 `Traced` 标记。

**预期结果**

- 列表对应条目出现 `Traced` 标记，卸载复核窗口优先展示追踪来源的残留（AC-10-1）。
- 嵌套安装（安装器再调用 `msiexec` 等子安装器）合并到**同一会话**，不产生重复条目；对同一会话追加追踪数据不覆盖已有记录（AC-10-2）。
- 追踪明细写入 `trace\<session_id>.jsonl`，可在复核窗口用「查看追踪来源」对照。

**注意事项**

- **Win8 及以上**使用 `Microsoft-Windows-Kernel-File` / `Microsoft-Windows-Kernel-Registry` 实时会话；**Win7** 退化为 `NT Kernel Logger` 独占会话，被其他工具（如进程监视器）占用时明确提示「当前系统上追踪不可用（会话被占用）」，不会假装成功（`docs/PRD.md` Q-02、AC-10-3）。
- 系统策略禁用 ETW 或权限不足时，给出明确原因提示，程序不崩溃。
- 事件字段缺失或路径无法还原时，条目记为 `partial_path` 并在界面提示「追踪可能不完整」；**此类条目不会进入清理的默认勾选集合**（AC-10-3）。
- 追踪本身**不依赖常驻服务**：未安装可选追踪服务时仍可在管理员会话下追踪，只是资源管理器右键入口与重启兜底会降级并提示（FR-10 规则 1、6）。
- 便携模式不提供追踪（入口禁用并说明原因）；可选内核 minifilter 驱动属 P3 条件能力，未满足签名与兼容性条件时不加载、直接回退 ETW 并提示（FR-10 规则 2、`docs/ROADMAP.md` 第 5 节）。

### 3.8 启动项管理

**适用场景**：查看并治理开机自启项（注册表 Run 键、启动文件夹、任务计划程序登录/启动任务、Store 应用启动项）。

**操作步骤**

1. 按 **Ctrl+Tab**（或 `/startup`）进入 Startup 视图：`startup-list`（Name / Publisher / Command / Source / Enabled）+ `startup-detail-panel` + `startup-action-bar`。
2. 用 `filter-bar` 按来源筛选：全部 / Run 键 / 启动文件夹 / 任务计划 / UWP（UWP 不可用时该项禁用并提示）。
3. 选中一项或多项，在 `startup-action-bar` 执行「启用 / 禁用 / 删除 / 新增」。新增时在对话框选择来源（当前用户 Run 键、所有用户 Run 键、启动文件夹）并填写名称与命令。
4. 右键或快捷键跳转来源：Ctrl+R 跳注册表键 / 文件夹 / 任务计划程序，Ctrl+E 打开所在目录；Ctrl+S 导出当前启动项列表为 HTML。

**预期结果**

- **Win8 及以上**：禁用写入 `StartupApproved\{Run,Run32,StartupFolder,StartupFolder32}` 的 `REG_BINARY` 首字节（`0x02` 启用 / `0x03` 禁用），与任务管理器「启动」页同源，状态一致（AC-11-1）。
- **Windows 7**：无该系统级机制，由本工具托管——禁用记录写入自有存储并把条目从 Run 键移入 `HKCU\Software\rust-uninstaller\DisabledStartup`；界面明确标注「此系统版本无系统级启停，禁用由本工具托管」，重新打开本工具该项仍显示为禁用（AC-11-1 的 Win7 分档）。
- 任务计划项以其自身启用状态为准（与任务计划程序一致），无需重启。
- 新增项在 F5 刷新后可见，并可再次禁用/删除（AC-11-2）。

**注意事项**

- **UWP 启动项**：Windows 没有面向第三方的全局枚举 API，本工具以任务计划配合 `SystemAppData` / `StartupApproved` 的存在性尽力探测；无法完整枚举时界面标注「UWP 启动项可能不完整」，并以 Debug 日志记录探测结果（不会用空白列表暗示「不存在」）（FR-11 规则 1、AC-11-5）。
- 便携模式下启动项启用/禁用/删除/新增一律禁用并提示改用标准安装版（零注册表写入硬约束，`docs/PRD.md` FR-12 规则 1/2、Q-12）；标准安装版下无权限读写的 HKLM 项或系统任务以 `limited_access` 灰底 + 锁标记，操作按钮禁用并提示需提权。
- 删除启动项为等级 1/2 确认（含来源键与影响说明）；Shift+Del 在 Startup 视图表示「删除所选启动项」（`docs/UI-UX-SPEC.md` §6）。
- 命令行解析失败（如 `REG_EXPAND_SZ` 内含未展开变量）时展示原文，不静默丢弃。

### 3.9 导出与日志

**适用场景**：留档、审计或排障。

**操作步骤**

1. **Ctrl+S** 打开 `export-dialog`，选择导出类型：
   - 「列表报告（HTML）」：当前视图（Uninstaller 当前分组 / Startup）。
   - 「复核清单（XML）」：当前复核清单（卸载向导或强制删除的复核树）。
   - 「列表数据（CSV）」：可选增强格式，不作为 GA 门槛。
2. 选择范围与保存路径（默认 `exports\<module>-<yyyyMMdd-HHmmss>.<ext>`，可点「浏览…」更换目录）。
3. 日志：在完成页或菜单打开 `log-viewer`，顶部固定显示版本与 build（`V0.1.0· build 2612301639`）、系统版本与架构、运行模式、是否提权、能力降级清单；用级别过滤（Error / Warn / Info / Debug）与关键字搜索定位；点「保存日志文件…」保存到指定位置。

**预期结果**

- HTML 报告为**单文件、无外部依赖、可离线打开**，含名称、版本、发布者、大小、安装日期、分组、来源，**不含卸载命令明文**（AC-08-1）。
- XML 可被解析，条目数与勾选状态与复核窗口一致（AC-08-2）。
- 日志逐条记录每次尝试与错误码；级别切换即时生效，保存的日志文件含版本与 build 号（AC-08-3、AC-08-4）。
- 日志文件位于数据根的 `logs\session-<ts>.log`，崩溃日志为 `logs\crash-<ts>.log`。

**注意事项**

- 导出的 HTML/XML/CSV 与日志均含**本机软件清单信息**，导出与保存前界面会固定提示「导出文件包含本机软件清单信息，请谨慎分享」（R-12）。
- 脱敏规则：命令行中匹配 `password`、`passwd`、`pwd`、`token`、`secret`、`key`、`license`、`licence`、`serial`、`activation`、`/p:`、`/pass` 的参数值替换为 `***`；用户目录 `C:\Users\<name>` 替换为 `C:\Users\%USER%`；注册表值数据不写入日志正文（`docs/DATA-MODEL.md` §4.4）。
- 目标目录不可写或磁盘满时就地提示含路径与错误码，不中断主流程（FR-08 异常分支）。
- `.reg` 备份文件本身包含完整注册表内容，属你有意产生的备份，界面会提示「备份含完整注册表内容」。

### 3.10 外观与语言

**适用场景**：调整主题、界面语言与工具栏位置。

**操作步骤**

1. 按 **F9** 打开 `preferences-dialog`，进入「外观」分组。
2. `theme-selector` 选择 明色 / 暗色 / 跟随系统；`language-selector` 选择 简体中文 / 繁體中文 / English；设置工具栏位置（上 / 下 / 侧）、是否显示次级工具栏与列表密度。
3. 其他分组按需调整：操作（卸载器超时、备份与隔离区、critical 输入确认）、扫描（是否包含 Store 分组、大小估算深度/条目上限、最近安装天数）、日志（级别、保留会话数）、排除列表（路径 / 发布者 / 键模式）、网络（是否允许浏览器跳转）、追踪（启用追踪、优先驱动增强、保留会话数）、关于（版本、build、许可、合规声明）。

**预期结果**

- 外观设置**立即生效并持久化**，无需重启；切换语言后已渲染文案即时重绘。
- 语言回退链：简体中文（默认，全量基线）← 繁体中文（台湾用语）← 英文；缺失翻译键回退简中并记 Debug 日志；配置中的非法语言值回退 `zh-CN` 并记 Warn（`docs/PRD.md` FR-09 规则 2、3、AC-09-1、AC-09-3）。
- 三种工具栏位置在任意窗口尺寸下不溢出；窄窗口（<960px）自动回落为「上」并保持配置值不被改写。

**注意事项**

- 繁体中文使用台湾用语（如 設定 / 搜尋 / 網格 / 檔案 / 複製 / 匯入），由人工审校，不做机器翻译直出（`docs/UI-UX-SPEC.md` §8.2、`docs/PRD.md` Q-07）。
- 首次启动（无配置文件）时语言跟随系统界面语言；非中文系统默认显示简中，M5 前不做英文自动切换（`docs/UI-UX-SPEC.md` §8.1）。
- 便携模式下「追踪」分组整体禁用并说明原因；驱动增强项在驱动不可用时禁用并说明。

### 3.11 快捷键全表

与 `docs/PRD.md` NFR-05、`docs/UI-UX-SPEC.md` §6 完全一致：

| 快捷键 | Uninstaller 视图 | Startup 视图 | 作用域与备注 |
| --- | --- | --- | --- |
| F1 | 帮助 | 帮助 | 全局（含快捷键表、支持矩阵、合规声明） |
| F5 | 刷新应用列表（全量重扫） | 刷新启动项列表 | 全局；有对话框打开时无效 |
| F9 | 偏好设置 | 偏好设置 | 全局 |
| Ctrl+Tab | 切到 Startup | 切回 Uninstaller | 全局；`search-box` 聚焦时仍生效 |
| Ctrl+S | 导出当前列表 HTML | 导出启动项 HTML | 全局（`export-dialog`） |
| Enter | 卸载/修改所选应用 | 打开所选启动项的详细信息 | 仅列表或详情有焦点时；`search-box` 聚焦时不生效 |
| Shift+Del | 强制删除所选应用 | 删除所选启动项 | 仅列表焦点；`search-box` 聚焦时等同「剪切文本」，不触发删除 |
| Ctrl+G | Google 搜索所选应用 | 不适用（置灰） | 列表焦点；无选中项时置灰 |
| Ctrl+R | 跳转注册表来源（失败降级为复制来源键） | 跳转启动项来源（注册表键 / 文件夹 / 任务计划程序） | 列表焦点 |
| Ctrl+E | 打开安装目录 | 打开所在目录 | 列表焦点 |
| Ctrl+W | 打开官网（仅 `http/https`） | 不适用（置灰） | 列表焦点；`network.browser_jumps_enabled=false` 时提示已禁用 |
| Esc | 清空搜索框 / 关闭当前对话框 | 同左 | 优先级：对话框 > 搜索框清空 > 清除多选 |
| Ctrl+A | 全选当前分组 | 全选当前列表 | 列表焦点；`search-box` 聚焦时选文本 |
| 方向键 / Shift+方向键 | 移动选择 / 连续多选 | 同左 | 列表焦点 |
| Alt+F4 | 关闭窗口（按 `confirm_on_exit` 决定是否确认） | 同左 | 全局 |

### 3.12 命令行概述

本工具提供 **5 个面向用户的公开参数**（参数大小写不敏感；未知参数输出用法并返回非零退出码；重复参数以最后一次为准）：

| 参数 | 作用 | 交付里程碑 |
| --- | --- | --- |
| `/startup` | 直接打开启动项视图 | M5 |
| `/store_apps` | 直接定位 Microsoft Store Apps 分组（Win7 提示「当前系统不支持」） | M5 |
| `/install [setupfile] [/install_log [logfile]]` | 启动安装追踪（缺少可执行文件或路径不存在时输出错误并返回非零） | M4（随 FR-10） |
| `/install_log [logfile]` | 与 `/install` 配套的安装日志路径，仅作归属参考 | M4（随 FR-10） |
| `/uninstall_service` | 卸载可选追踪服务与 `PendingDeleteCleanup` 计划任务；重复执行幂等 | M4（随 FR-10） |

- 单实例互斥：已有实例运行时，参数会转发给现有实例并正常退出，不产生重复窗口（FR-14 规则 4）。
- **退出码口径**：本版本仅约定 **0 = 成功、非 0 = 失败**；完整的退出码取值集合与数值映射在 **M4** 实现时固化并回写 [`docs/CLI-REFERENCE.md`](CLI-REFERENCE.md) §1.3。在回填之前，脚本只应判断「0 / 非 0」，**不要硬编码具体数字**（`docs/PRD.md` FR-14 规则 6）。
- 界面与日志中的错误码（如 `policy.protected_hit`，见 `docs/ARCHITECTURE.md` §15.6）与进程退出码是两套体系，不要混用。
- 完整性参数说明、退出码约定与脚本示例见 [`docs/CLI-REFERENCE.md`](CLI-REFERENCE.md)。
- `/internal:apply-op`、`/internal:pending-cleanup` 等**内部参数**不属于公开 CLI，不在帮助与文档中作为用户接口承诺（FR-14 规则 5）；其中内部维护参数（如 `/internal:pending-cleanup`）在便携模式会被拒绝执行并输出原因说明。

---

## 4. 数据、隐私与安全

### 4.1 完全本地，无遥测

- **不采集、不上传**任何软件清单或使用遥测；`config.json` 的 `telemetry.enabled` 恒为 `false`，界面上不提供开启入口（NFR-08、`docs/DATA-MODEL.md` §2.9）。
- **无运行时下载**：程序不动态下载并执行代码；构建脚本亦禁止网络访问（NFR-08、`docs/ARCHITECTURE.md` §15.4）。
- **无自建网络面**：程序自身不启动任何网络监听；单实例与命令行参数转发走**命名管道**（本机 IPC），不监听 TCP 端口（`docs/ARCHITECTURE.md` §4.2 `src/single_instance.rs`）。
- **唯一的对外动作由你触发**：Ctrl+W（打开官网）与 Ctrl+G（Google 搜索）通过系统默认浏览器打开外部 URL，且仅允许 `http/https`；可在偏好设置关闭（`network.browser_jumps_enabled=false`）后彻底停用（NFR-04、FR-03 规则 4、5）。

### 4.2 日志与导出的脱敏

- HTML/XML/CSV 导出**结构上不包含卸载命令字段**；日志只记录 `command_sanitized`（脱敏后的命令行）与错误码（FR-08 规则 1、`docs/DATA-MODEL.md` §4.4）。
- 敏感参数值（`password` / `token` / `key` / `license` / `serial` / `activation` 等）替换为 `***`；用户名替换为 `%USER%`；注册表值数据不写入日志正文。
- 导出与保存日志前，界面固定提示文件包含本机软件清单信息。

### 4.3 备份、隔离区与恢复

| 机制 | 默认 | 保留 | 如何恢复 |
| --- | --- | --- | --- |
| 注册表 `.reg` 备份 | **开启**（`cleanup.backup_registry=true`） | 最近 10 个会话目录（`backups\<session>\<seq>-<hash>.reg`） | 双击 `.reg` 文件导入（UTF-16LE，`Windows Registry Editor Version 5.00` 格式，人工可读） |
| 可选隔离区 | **关闭**（`cleanup.quarantine_files=false`） | 7 天或最近 10 份会话，到期自动清理并在清理前记 Info 日志 | 在到期前从 `quarantine\<session>\<相对路径>` 手工拷回 |
| 删除清单与日志 | 开启 | 卸载会话最近 50 个（其中含失败的最近 10 个）；日志最近 10 个会话 | 在 `log-viewer` 与卸载会话记录中按路径/键回溯被删项 |

依据：`docs/PRD.md` FR-05 规则 6、7、NFR-04；`docs/ARCHITECTURE.md` ADR-008、§9.6；`docs/DATA-MODEL.md` §7。

### 4.4 误删保护

- 内置系统关键路径与发布者白名单 + 用户排除列表：命中项 `locked`，**不可勾选、不可执行**（NFR-04、AC-05-3）。
- 三级风险分级与**默认勾选 `safe && !locked`**；`caution` / `critical` 需二次确认，`critical` 需输入名称（NFR-04、AC-05-2）。
- 注册表删除前自动 `.reg` 备份，备份失败即中止该分支删除。
- 重解析点（符号链接 / junction）只删除链接本身，绝不递归目标（`docs/ARCHITECTURE.md` §9.3）。
- 执行顺序固定为「先 unpin、再删文件、后删目录、最后删注册表分支」等阶段顺序，避免顺序错乱导致误删（`docs/ARCHITECTURE.md` ADR-009、`docs/DATA-MODEL.md` §5.1）。

### 4.5 彻底移除本工具与数据

1. 运行 `RemoveService.cmd` 或 `rust-uninstaller.exe /uninstall_service`（卸载可选追踪服务与 `PendingDeleteCleanup` 计划任务，幂等）。
2. 在 Windows「应用/功能」中卸载 rust-uninstaller（卸载程序会清理本工具创建的计划任务）。
3. 手工删除数据目录：安装模式 `%APPDATA%\rust-uninstaller` 与 `%LOCALAPPDATA%\rust-uninstaller`；便携模式删除程序目录及其 `data\`。
4. 删除前请确认不再需要 `backups\` 中的 `.reg` 备份与 `logs\` 中的排障日志。

---

## 5. 故障排查速查表

| 症状 | 可能原因 | 处理 | 详见 |
| --- | --- | --- | --- |
| 启动即报「系统图形驱动不支持 OpenGL 2.0」/ 黑屏 | 显卡驱动缺失或仅 GL 1.1，或处于 RDP 会话 | 按错误界面三项建议：更新显卡驱动 / 改用本机会话 / 使用 CLI 参数；点「保存日志」后反馈 | FAQ Q-18 |
| 启动后大部分按钮灰掉，顶部出现权限横幅 | asInvoker 形态下权限不足（非管理员组登录、策略禁止提权或拒绝 UAC）；标准安装版拒绝 UAC 时进程不会启动 | 点横幅「以管理员身份重新启动」，或改用标准安装版；只读下仍可浏览、搜索、排序、详情与跳转（注册表跳转除外）及导出 HTML | FAQ Q-01、Q-02 |
| 列表中看不到 Microsoft Store Apps 分组 | 系统为 Windows 7（无 Appx 能力） | 正常现象，属版本限制；`/store_apps` 也会提示不支持 | FAQ 第 G 组（平台与兼容性） |
| 卸载后仍有文件或注册表项 | 该软件未提供卸载器信息、安装时未开启追踪、启发式规则未命中 | 用强制卸载补扫；下次安装前先用 Install & Trace | FAQ Q-03、Q-04 |
| 卸载向导长时间停在「运行卸载器」 | 自带卸载器弹窗等待或卡死 | 倒计时结束后弹窗暂停等待（不自动执行破坏性动作），显式选「终止卸载器」或「转为强制删除」；可调低 `timeouts.uninstaller_secs` | FAQ Q-05 |
| 清理后提示「需重启完成」，重启后仍显示待处理 | 文件被系统占用；便携模式无开机任务；任务计划被策略禁用 | 在 `pending-delete-panel` 点「重试」或「打开日志」查错误码；便携模式改为「登录后由本程序执行」 | FAQ Q-06、Q-07 |
| 禁用启动项后任务管理器状态没变 | Win7 无 `StartupApproved`，由本工具托管；或该任务计划项状态由其自身控制 | 查看 `startup-detail-panel` 的「启用机制」说明；任务计划项请以任务计划程序为准 | FAQ Q-14 |
| Win7 提示「当前系统上追踪不可用（会话被占用）」 | `NT Kernel Logger` 独占会话被其他工具占用 | 关闭占用该会话的工具（如进程监视器）后重试；或改用 Win8+ 环境追踪 | FAQ Q-11 |
| 追踪结果中有条目带 `partial_path` 且默认未勾选 | 事件字段缺失导致路径无法还原 | 正常降级：该类条目仅展示、不进入默认勾选；可人工核对后在复核中手动勾选 | FAQ Q-12 |
| 便携版无法使用「Install & Trace」、`/uninstall_service` 与启动项启停/增删 | 便携模式零注册表/零服务/零计划任务写入硬约束 | 改用标准安装版；便携版仍可浏览、搜索、排序、查看详情与导出 HTML | FAQ Q-13 |
| 便携版提示「只读运行：设置变更不会保存」 | 程序目录不可写（只读介质 / 受保护目录） | 换到可写介质，或把程序放到用户目录下运行 | FAQ Q-16 |
| 报告或日志里出现 `C:\Users\%USER%` 与 `***` | 脱敏机制生效（用户名与敏感参数被替换） | 正常行为，无需处理 | FAQ Q-19 |
| 日志目录找不到 / 想查看崩溃日志 | 数据根因安装或便携形态不同 | 安装模式看 `%LOCALAPPDATA%\rust-uninstaller\logs\`，便携模式看 `<exe>\data\logs\`；也可从 `log-viewer` 点「打开日志目录」 | FAQ Q-20 |
| 误删了注册表分支或文件 | 需要回滚 | 导入 `backups\<session>\*.reg`；启用过隔离区的从 `quarantine\<session>\` 拷回（7 天内） | FAQ Q-21 |
| 安装或运行被 SmartScreen / 杀软拦截 | 未签名构建或启发式误报 | 核对来源与 sha256 校验值；按反馈流程提交误报信息，不要关闭杀软后再运行来路不明的副本 | FAQ Q-24 |
| 需要反馈缺陷或提功能建议 | — | 附版本与 build、系统版本与架构、复现步骤、脱敏日志片段；提交渠道见 `.github/CONTRIBUTING.md` | FAQ Q-25 |

---

## 6. 相关文档

- [`docs/PRD.md`](PRD.md)：产品需求文档（唯一需求来源，FR-01~FR-14、NFR-01~NFR-08、验收标准）。
- [`docs/UI-UX-SPEC.md`](UI-UX-SPEC.md)：界面与交互规范（语义化 id 全清单、确认分级、快捷键、文案风格）。
- [`docs/FAQ.md`](FAQ.md)：常见问题（结论 + 依据 + 操作）。
- [`docs/CLI-REFERENCE.md`](CLI-REFERENCE.md)：命令行参数与退出码参考。
- [`docs/ARCHITECTURE.md`](ARCHITECTURE.md)：系统架构、存储路径、提权与延迟删除机制。
- [`docs/DATA-MODEL.md`](DATA-MODEL.md)：数据模型、`config.json` 字段与默认值、脱敏规则。
- [`docs/RISKS.md`](RISKS.md)：风险登记册（含 R-12 日志泄露、R-13 Win7 兼容性）。
- [`docs/ROADMAP.md`](ROADMAP.md)：里程碑与功能交付节奏（M1~M6）。
- [`README.md`](../README.md)：项目概览与文档索引。

---

<div align="right">

`V0.1.0· build 2612301639`

</div>
