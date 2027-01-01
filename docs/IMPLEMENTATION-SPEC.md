# 实施上下文规格书

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/IMPLEMENTATION-SPEC.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 已交付（完整版）：产品侧 §0~§5 由产品经理撰写，技术侧 §6~§10 由架构师撰写，两侧已交叉核对（章节编号、裁决结论、门禁编号、MSRV 与许可口径一致） |
| 责任人 | 许清楚（产品经理，产品侧 §0~§5）；高见远（架构师，技术侧 §6~§10）；工程师按 §7~§10 落地，QA 按 §9 验收 |
| 关联文档 | `docs/PRD.md`、`docs/ROADMAP.md`、`docs/PROJECT-KICKOFF.md`、`docs/USER-GUIDE.md`、`docs/FAQ.md`、`docs/QA-PLAN.md`、`docs/TASKS.md`、`docs/STATE.md`、`docs/RISKS.md`、`docs/ARCHITECTURE.md`、`docs/API-REFERENCE.md`、`docs/DATA-MODEL.md`、`docs/CLI-REFERENCE.md`、`docs/UI-UX-SPEC.md` |

## 目录

- [0. 结论先行](#0-结论先行)
- [1. 项目核心目标与预期成果](#1-项目核心目标与预期成果)
  - [1.1 一句话定位](#11-一句话定位)
  - [1.2 三个正交目标与可衡量指标](#12-三个正交目标与可衡量指标)
- [2. 功能模块清单与优先级](#2-功能模块清单与优先级)
  - [2.1 FR-01~FR-14 优先级与里程碑](#21-fr-01fr-14-优先级与里程碑)
  - [2.2 M1 v0.2.0 Must 范围](#22-m1-v020-must-范围)
- [3. 目标用户与端到端场景](#3-目标用户与端到端场景)
  - [3.1 用户画像](#31-用户画像)
  - [3.2 端到端场景](#32-端到端场景)
- [4. 非目标与范围边界](#4-非目标与范围边界)
- [5. 需求裁决与验收口径](#5-需求裁决与验收口径)
  - [5.1 D5 与 Q-11：UAC 权限模型（方案 A）](#51-d5-与-q-11uac-权限模型方案-a)
  - [5.2 D6：便携零例外硬约束](#52-d6便携零例外硬约束)
  - [5.3 D7：partial_path 处置与卸载器超时默认动作](#53-d7partial_path-处置与卸载器超时默认动作)
  - [5.4 D8：Q-04、Q-06、Q-07、Q-08](#54-d8q-04q-06q-07q-08)
  - [5.5 AC-05-2 与 AC-13-1~3 最终验收口径](#55-ac-05-2-与-ac-13-13-最终验收口径)
  - [5.6 D2 与 D4 裁决记录及回写责任](#56-d2-与-d4-裁决记录及回写责任)
- [6. 技术栈与运行环境要求](#6-技术栈与运行环境要求)
  - [6.1 语言与工具链](#61-语言与工具链)
  - [6.2 关键依赖](#62-关键依赖)
  - [6.3 构建与打包工具](#63-构建与打包工具)
  - [6.4 运行环境与兼容基线](#64-运行环境与兼容基线)
  - [6.5 本机实测环境与就绪判据](#65-本机实测环境与就绪判据)
- [7. 代码风格与目录结构约定](#7-代码风格与目录结构约定)
  - [7.1 工作区与目录树](#71-工作区与目录树)
  - [7.2 分层与依赖方向](#72-分层与依赖方向)
  - [7.3 命名规范](#73-命名规范)
  - [7.4 文件规模与拆分](#74-文件规模与拆分)
  - [7.5 格式化、静态检查与安全红线](#75-格式化静态检查与安全红线)
  - [7.6 语义化 id 与注释约定](#76-语义化-id-与注释约定)
- [8. 接口、数据模型与异常处理要求](#8-接口数据模型与异常处理要求)
  - [8.1 trait 与接口清单](#81-trait-与接口清单)
  - [8.2 数据模型与存储要点](#82-数据模型与存储要点)
  - [8.3 错误层级、错误码与日志字段](#83-错误层级错误码与日志字段)
  - [8.4 超时、降级与部分失败策略](#84-超时降级与部分失败策略)
  - [8.5 配置与数据路径](#85-配置与数据路径)
- [9. 各阶段交付物与验收标准](#9-各阶段交付物与验收标准)
  - [9.1 M1 任务与验收判据](#91-m1-任务与验收判据)
  - [9.2 M1 门禁与构建矩阵](#92-m1-门禁与构建矩阵)
  - [9.3 M1 出口判据与外部依赖](#93-m1-出口判据与外部依赖)
  - [9.4 M2~M6 移交判据](#94-m2m6-移交判据)
- [10. 实施顺序与依赖图](#10-实施顺序与依赖图)
  - [10.1 任务依赖图](#101-任务依赖图)
  - [10.2 已裁决项、阻塞项与回写责任](#102-已裁决项阻塞项与回写责任)

---

## 0. 结论先行

| 维度 | 结论与证据 |
| --- | --- |
| 产品定位 | Windows-only 专业卸载与系统清理工具，纯 Rust 原生 `egui/eframe` 单二进制，clean-room 参考 CrystalIDEA Uninstall Tool v3.8.2 的公开功能分类与交互模式（`docs/PRD.md:49-62`、`docs/PROJECT-KICKOFF.md:44-46`） |
| 需求基线 | `FR-01~FR-14`、`NFR-01~NFR-08`、56 条 AC 编号自洽；`docs/PRD.md` 是唯一需求与验收标准来源（`docs/PRD.md:10`、`docs/PRD.md:106-121`、`docs/PROJECT-KICKOFF.md:34`） |
| 裁决状态 | `docs/PRD.md` §8 的 Q-01~Q-14 全部已裁决；D5 = Q-11 方案 A、D6 = 便携零例外硬约束、D7 = `partial_path` 与超时默认动作推荐方案、D8 = Q-04/06/07/08；T05 已完成并归档（`docs/PRD.md:601-630`、`docs/TASKS.md:52`、`docs/TASKS.md:111-114`） |
| 首阶段产品范围 | M1 / v0.2.0：四类分组应用列表、扫描去重、搜索排序、详情跳转、UAC 权限框架与简中文案基线（`docs/ROADMAP.md:123-133`、`docs/PRD.md:108-110`、`docs/PRD.md:120`） |
| 当前仓库状态 | **M0 文档基线（`0.1.0`）+ M1 工程落码**：`Rust` 三 crate 工作区（`uninstaller-core`/`-platform`/`-app`）、`crates/uninstaller-core` 65 个源文件（7469 行，含 T10 扫描与 D7 落位单测）、`crates/uninstaller-platform` 20 个源文件（三视图卸载键/MSI/Store/图标/能力探测/L2 契约测试/`apps_cache` SQLite 端）、app 最小骨架与 `Cargo.toml`/`Cargo.lock`/`rust-toolchain.toml`/`LICENSE`/`resources/`/`assets/` 已落盘；工作树 122 个文件（文档侧 23 + 工程侧 99；`docs/` 16 份、全仓库 Markdown 20 份，`git ls-files --cached --others --exclude-standard` 实测）；T01~T03 已完成、T07/T08/T09/T10 代码完成但部分判据受本机环境阻塞（`cl.exe` 不在 PATH 且缺 UCRT/Windows SDK 头文件致 `C1034: stdio.h: 不包括路径集`，GNU 侧 `dlltool` 无配套 `as.exe`，B1~B4 链接、`cargo test --workspace`、platform L2 契约测试、SQLite 端与 GATE-04 覆盖率不可实测；ADR-010 十二项运行时探测代码就位、运行实测待补）、T11~T16 未开始；**本轮不升版**（待 T16 通过统一升 `0.2.0`）（`docs/STATE.md` §1~§3、`docs/TASKS.md:55-57`、`docs/TASKS.md:76-79`、`docs/PROJECT-KICKOFF.md:183`） |

---

## 1. 项目核心目标与预期成果

### 1.1 一句话定位

面向 Windows 桌面平台的专业卸载与系统清理工具，采用**纯 Rust 原生 `egui/eframe`** 实现（全栈 Rust，无 WebView、无前端运行时），单二进制为核心，提供安装版与便携版两种分发形态（`docs/PRD.md:49-51`、`docs/PROJECT-KICKOFF.md:44-46`）。参考 CrystalIDEA Uninstall Tool v3.8.2 的公开交互模式与功能分类，但不复用其名称、商标、代码、私有数据结构与资源，独立设计与实现（`docs/PRD.md:53-62`）。

### 1.2 三个正交目标与可衡量指标

| 目标 | 内容（`docs/PRD.md:43-47`） | 可衡量成功指标与证据 |
| --- | --- | --- |
| 全面可见 | 以统一列表覆盖桌面应用、系统更新与组件、隐藏项、Microsoft Store Apps 四类来源，提供准确安装信息、大小估算与来源追溯（`docs/PRD.md:45`） | 四类分组计数之和 = 去重后条目总数；同一应用存在于 HKLM 64 位与 `Wow6432Node` 时仅 1 行、来源标签数 = 实际来源键数（AC-01-2，`docs/PRD.md:149`）；`apps_cache` 命中冷启动至首屏 ≤2s、万级条目阶段 A 扫描 ≤3s（缓存预热后 P95）、搜索响应 ≤100ms、帧率 ≥30fps、主线程单次阻塞 ≤50ms（NFR-01，`docs/PRD.md:414-421`） |
| 彻底清理 | 「内置卸载器 → 残留深度扫描（启发式 + 安装追踪）→ 复核勾选 → 强制删除兜底」分层机制；**覆盖度以追踪数据与启发式规则命中为界，不承诺 100% 检出**（`docs/PRD.md:46`） | 默认勾选集合严格等于 `safe && !locked`（受保护发布者与用户排除通过 `locked` 置位）；取消勾选项 100% 不进入删除队列且日志可查（AC-04-1、AC-05-2，`docs/PRD.md:205`、`docs/PRD.md:227`）；受保护项被删数 = 0（QG-04，`docs/QA-PLAN.md:51`）；超时后不自动执行破坏性动作（AC-04-2，`docs/PRD.md:206`） |
| 安全可控 | 风险分级、白名单、默认最小勾选、二次确认、操作日志与权限最小化，保证动作可预期、可复核、可追溯（`docs/PRD.md:47`） | 权限错误统一映射「操作 + 受影响对象 + 错误码 + 建议动作」（AC-13-3，`docs/PRD.md:383`）；asInvoker 形态下只读清单 100% 可用、写操作 100% 拦截有提示、静默失败数 = 0（AC-13-2、QG-03，`docs/PRD.md:382`、`docs/QA-PLAN.md:50`）；便携版零注册表/零服务/零计划任务写入差异为空（AC-12-1，`docs/PRD.md:362`）；导出 HTML 无卸载命令明文、日志逐次尝试与错误码可查（AC-08-1/3，`docs/PRD.md:285`、`docs/PRD.md:287`） |

---

## 2. 功能模块清单与优先级

### 2.1 FR-01~FR-14 优先级与里程碑

优先级定义：**P0 = Must have（GA 门槛）**，**P1 = Should have（GA 应有）**，**P2 = Could have（增强，按资源排期）**，**P3 = Won't have in v1.0**（`docs/PRD.md:104`、`docs/ROADMAP.md:24-31`）。

| 编号 | 功能名称 | 优先级 / MoSCoW | 目标里程碑 | 一句话说明 | 证据 |
| --- | --- | --- | --- | --- | --- |
| FR-01 | 应用列表与扫描 | P0 / Must | M1 / v0.2.0 | 四类分组统一呈现注册表、Windows Installer、Appx/MSIX 与隐藏项 | `docs/PRD.md:108` |
| FR-02 | 搜索与筛选 | P0 / Must | M1 / v0.2.0 | 即时模糊匹配、Esc 清空、按名称/大小/日期排序并记忆 | `docs/PRD.md:109` |
| FR-03 | 软件信息查看 | P0 / Must | M1 / v0.2.0 | 详情面板与注册表/目录/官网/搜索四项跳转快捷键 | `docs/PRD.md:110` |
| FR-04 | 卸载向导 | P0 / Must | M2 / v0.3.0 | 自带卸载器调用、超时与进程终止、残留复核勾选；超时不自动破坏 | `docs/PRD.md:111`、`docs/PRD.md:198` |
| FR-05 | 残留文件与注册表清理 | P0 / Must | M2 / v0.3.0 | 启发式 + 追踪数据、三级风险分级、占用检测与重启延迟删除 | `docs/PRD.md:112`、`docs/PRD.md:219` |
| FR-06 | 强制卸载（Force Removal） | P1 / Should | M3 / v0.4.0 | 跳过卸载器，清理服务/驱动/COM/文件关联/快捷方式并 unpin | `docs/PRD.md:113` |
| FR-07 | 批量卸载与批量强制删除 | P1 / Should | M3 / v0.4.0 | 多选、合并残留清单供复核、仅删除列表项；`Batch Uninstall` 仅 Store Apps | `docs/PRD.md:114`、Q-04 `docs/PRD.md:610` |
| FR-08 | 导出与日志 | P1 / Should | M3 / v0.4.0 | HTML 列表报告、XML 残留清单、详细操作日志与保存 | `docs/PRD.md:115` |
| FR-09 | 多语言与主题 | P1 / Should | M5 / v0.6.0 | 简中→繁中→英回退链、语言持久化与明/暗/跟随系统；人工审校 | `docs/PRD.md:116`、Q-07 `docs/PRD.md:613` |
| FR-10 | 安装追踪器（Install Tracker） | P2 / Could | M4 / v0.5.0 | ETW 实时追踪优先，可选内核 minifilter（P3），嵌套合并与追加 | `docs/PRD.md:117` |
| FR-11 | 启动项管理（Startup Manager） | P1 / Should | M4 / v0.5.0 | Run 键/启动文件夹/任务计划/UWP，启停增删与来源跳转 | `docs/PRD.md:118` |
| FR-12 | 便携模式与配置隔离 | P2 / Could | M5 / v0.6.0 | U 盘运行、零注册表/服务/计划任务写入、配置随程序目录 | `docs/PRD.md:119`、`docs/PRD.md:356-362` |
| FR-13 | 权限与 UAC 处理 | P0 / Must | M1 / v0.2.0 | 安装版 `requireAdministrator`、便携版 `asInvoker` 且零系统写入 | `docs/PRD.md:120`、`docs/PRD.md:370-383` |
| FR-14 | 命令行与系统工具集成 | P2 / Could | M5 / v0.6.0 | `/startup`、`/store_apps`、`/install`、`/install_log`、`/uninstall_service` | `docs/PRD.md:121`、`docs/PRD.md:392` |

> 交付节奏补充：简中文案基线随 M1 落地，繁中/英文词条与主题切换在 M5 交付（FR-09，`docs/PRD.md:123`）；`/install`、`/install_log`、`/uninstall_service` 随 FR-10 在 M4 先行交付，`/startup`、`/store_apps` 在 M5 交付，FR-14 整体验收在 M5 完成（`docs/PRD.md:392`、`docs/ROADMAP.md:159`、`docs/ROADMAP.md:170`）。

### 2.2 M1 v0.2.0 Must 范围

M1 / v0.2.0 覆盖 **FR-01、FR-02、FR-03、FR-13** 四项 P0 功能需求，以及 NFR-01 性能、NFR-02 兼容性、NFR-03 权限、NFR-04 只读部分、NFR-05 可用性与无障碍、NFR-06 可维护性与 i18n、NFR-07 可靠性、NFR-08 合规与供应链安全（`docs/ROADMAP.md:125-126`、`docs/PRD.md:108-110`、`docs/PRD.md:120`）。

| 范围项 | 产品侧判据与证据 |
| --- | --- |
| 四类分组列表与扫描去重 | 四类固定分组，去重键 `(规范化名称, 发布者, 锚点)`，来源键为多值属性不参与去重；阶段 A 枚举与去重、阶段 B 大小估算/图标/详情异步补充，AC-01-1~4（`docs/PRD.md:129-152`、`docs/ROADMAP.md:128-131`） |
| 搜索、排序与筛选记忆 | 即时模糊匹配名称/发布者/安装路径、Esc 清空、排序与列宽持久化，搜索 ≤100ms，AC-02-1~4（`docs/PRD.md:154-170`、`docs/ROADMAP.md:128`） |
| 详情面板与四项跳转 | 版本/发布者/路径/日期/大小/官网/分组/来源键/Traced/卸载命令脱敏预览；Ctrl+R/E/W/G 四项跳转，Ctrl+R 失败降级复制来源键，AC-03-1~3（`docs/PRD.md:172-189`） |
| UAC 权限框架 | 安装版 `requireAdministrator`、便携版 `asInvoker` 且零系统写入；asInvoker 形态只读清单与写操作拦截清单，权限错误映射，AC-13-1~3（`docs/PRD.md:368-384`、`docs/ROADMAP.md:132`） |
| 简中文案基线 | 界面无硬编码文案、缺失键回退 `zh-CN` 并记 Debug；多语言切换与主题切换留待 M5（`docs/PRD.md:123`、`docs/ROADMAP.md:57`、`docs/ROADMAP.md:126`） |
| 平台冒烟与降级登记 | Win7/Win8.1/Win10/Win11（x86/x64，Win11 ARM64 通过 x64 模拟）冒烟通过并登记降级项，Win7 覆盖 SP1 实机与 RDP 会话（`docs/PRD.md:429-442`、`docs/ROADMAP.md:133`） |

---

## 3. 目标用户与端到端场景

### 3.1 用户画像

| 角色 | 特征与核心痛点 | 核心诉求 | 主要依赖功能 | 证据 |
| --- | --- | --- | --- | --- |
| 个人用户 | 日常装机与软件更替，1~3 台 PC；卸载后残留占空间、找不到 Store 应用入口 | 快速确认目标、干净卸载并复核残留，避免误删 | FR-01、FR-02、FR-04、FR-05 | `docs/PRD.md:78`、`docs/USER-GUIDE.md` 用户旅程 |
| IT 管理员 | 终端软件标准化与故障排查；需要批量清理、命令行与可审计日志、启动项溯源 | 批量合并复核、脚本化调用、导出留档 | FR-07、FR-08、FR-11、FR-14 | `docs/PRD.md:79` |
| 极客/高级用户 | 熟悉注册表、服务、COM、进程与驱动；需跳过损坏卸载器 | 强制删除兜底、来源可追溯、细粒度控制 | FR-03、FR-05、FR-06、FR-10 | `docs/PRD.md:80` |
| 企业运维 | 镜像制作、重装前清理、U 盘现场维护；不能污染系统注册表 | 便携零系统痕迹、换盘符偏好保留、日志导出到 U 盘 | FR-12、FR-13、FR-08、FR-14 | `docs/PRD.md:81` |

> 角色、痛点与主要依赖功能以 `docs/PRD.md:76-81` 为准；「核心诉求」归纳自同表与用户故事（`docs/PRD.md:91-98`），详见 `docs/PROJECT-KICKOFF.md:97-106`。

### 3.2 端到端场景

| 场景 | 前置与触发 | 关键步骤与预期结果 | 关联需求 / AC 与证据 |
| --- | --- | --- | --- |
| A 常规卸载 | 标准安装版已提权、四类分组列表扫描完成、目标非 `forced_only`；选中目标按 Enter / 右键「卸载」 | 确认目标 → 进程检测 → 调用自带卸载器（600s 默认超时）→ 深度残留扫描 → `wizard-review-tree` 复核（默认勾选 `safe && !locked`）→ `.reg` 备份与删除 → 结果摘要与日志；取消勾选零删除 | FR-04、FR-05；AC-04-1~4、AC-05-1~5（`docs/PRD.md:85`、`docs/PRD.md:197-209`、`docs/PRD.md:225-230`） |
| B 损坏卸载器 / 强制卸载 | 卸载器缺失、报错、挂起，或命中 `rule.forced-only.microsoft-edge`；Shift+Del / 右键「强制删除」 | 二次确认跳过卸载器 → 全量分类复核（服务/驱动、COM、文件关联、快捷方式、计划任务与文件/注册表残留）→ unpin 先于文件删除 → 按风险分级确认；不执行任何 `UninstallString` | FR-06、FR-04 规则 6；AC-06-1~4（`docs/PRD.md:86`、`docs/PRD.md:202`、`docs/PRD.md:239-250`） |
| C 安装后精准清理（Install & Trace） | 标准安装版管理员会话、ETW 可用（Win7 退化为 `NT Kernel Logger` 独占会话且未被占用）；`/install` 或入口触发 | 建立 ETW 会话 → 运行安装程序并关联进程树 → 记录文件/注册表/重命名事件 → 嵌套合并与追加 → 条目标记 `Traced`；`partial_path` 强制 `risk >= caution`、默认不勾选、可人工核对后手动勾选并走等级 2/3 确认 | FR-10、FR-04、FR-05；AC-10-1~3、AC-05-1（`docs/PRD.md:87`、`docs/PRD.md:316-327`、`docs/PRD.md:322`） |
| D 启动项治理 | Win8+ 与任务管理器同源 `StartupApproved`；Win7 标准安装版按「本工具托管」口径；Ctrl+Tab 进入 Startup 视图 | 按来源/命令行筛选 → 禁用或删除（二次确认）→ F5 刷新 → Ctrl+S 导出 HTML；UWP 无法完整枚举时显示「UWP 启动项可能不完整」；便携版按 D6 禁用启停/增删并提示改用标准安装版 | FR-11、FR-08；AC-11-1~5、AC-08-1（`docs/PRD.md:88`、`docs/PRD.md:336-348`、`docs/USER-GUIDE.md:456`） |
| E 现场维护（便携版） | U 盘便携包（可执行文件、`portable.flag`、`README.txt`、可写 `data\`）；`asInvoker` 最小权限 | 相对路径读取配置与缓存 → 浏览/搜索/排序/详情与导出 HTML、程序目录 `data\` 内偏好设置 → 导出日志到 U 盘；主进程与任何子进程零 `HKCU`/`HKLM`/服务/计划任务写入；需管理员权限的动作禁用并提示改用标准安装版，不触发追踪服务、右键扩展与 `PendingDeleteCleanup` 计划任务 | FR-12、FR-13、FR-08；AC-12-1~4（`docs/PRD.md:89`、`docs/PRD.md:356-366`、`docs/USER-GUIDE.md:141-152`） |
| F asInvoker 形态只读降级 | 便携版、非管理员组登录或策略禁止提权；拒绝 UAC 或权限不足 | `permission-banner` 常驻 → 只读清单（浏览、搜索、排序、详情与跳转（注册表跳转除外）、HTML 导出）100% 可用 → 写操作拦截清单 100% 拦截有提示 → 可点击「以管理员身份重新启动」，再次被拒或策略禁止不弹模态、不循环提权；**标准安装版拒绝 UAC 时 Windows 不启动进程** | FR-13、NFR-03；AC-13-1~3、QG-03（`docs/PRD.md:370-383`、`docs/FAQ.md:83-92`、`docs/QA-PLAN.md:50`） |

---

## 4. 非目标与范围边界

| 非目标 / 边界 | 口径与证据 |
| --- | --- |
| 自动更新 | 无自动检查/下载/安装更新通道；升级方式为覆盖安装（安装版）或替换可执行文件并保留 `data\`（便携版）；构建脚本禁止网络访问、无运行时下载（`docs/FAQ.md:441-447`、`docs/USER-GUIDE.md:127-131`、`docs/PROJECT-KICKOFF.md:85`） |
| 静默无人值守卸载 | 明确排除「无人值守静默自动卸载」（`docs/PRD.md:68`）；所有删除动作须经复核勾选与分级二次确认，超时不自动执行破坏性动作（`docs/PRD.md:198`、`docs/PRD.md:455`、`docs/PRD.md:206`） |
| macOS / Linux 及 Win XP/Vista | 明确不支持；仅预留平台抽象接口，本版本不交付非 Windows 实现（`docs/PRD.md:68`、`docs/PRD.md:438-441`） |
| 运行期降权 | 安装版与便携版为两条构建配置，**不做运行期降权**（`docs/PRD.md:378`、`docs/PROJECT-KICKOFF.md:88`、`docs/PRD.md:615`）；只读降级仅发生在 asInvoker 形态（Q-11，`docs/PRD.md:617`） |
| 便携版系统级写入 | 便携零例外硬约束：主进程与提权子进程均不写 `HKCU`/`HKLM`、系统服务与计划任务；需管理员权限的动作在便携模式下禁用并提示改用标准安装版（`docs/PRD.md:356-362`、`docs/PRD.md:375`、`docs/PRD.md:618`） |
| 第三方软件安装与升级 | 明确排除；「Install & Trace」仅启动安装程序并追踪其文件/注册表改动（`docs/PRD.md:68`、`docs/PRD.md:313-316`） |
| 其余 PRD 明示非目标 | 通用磁盘清理、注册表整体优化、杀毒/反恶意软件、系统还原点替代、云端账号与遥测；替换 Windows「添加/删除程序」列为 P3、不作为 GA 门槛（`docs/PRD.md:68`、`docs/PRD.md:393`） |
| P3 条件性能力 | 内核 minifilter 驱动正式发布、原生 ARM64 编译、超过 3 种语言全量翻译、非 Windows 平台抽象实现不纳入 v1.0 门槛（`docs/ROADMAP.md:209`、`docs/PRD.md:317`、`docs/PRD.md:440`） |

---

## 5. 需求裁决与验收口径

### 5.1 D5 与 Q-11：UAC 权限模型（方案 A）

**裁决结论**：安装版维持 `requireAdministrator`（AC-13-1 与 QA B1/TC-PERM-001 不变），用户拒绝 UAC 时 Windows 不启动进程、不进入只读模式；「拒绝 UAC 后只读」限定为 **asInvoker 形态**（便携版、非管理员组登录、策略禁止提权）。不做运行期降权（`docs/PRD.md:617`、`docs/TASKS.md:111`、`docs/QA-PLAN.md:599`、`docs/USER-GUIDE.md:122-125`）。

- **只读功能清单**（asInvoker 形态 100% 可用）：浏览、搜索、排序、详情与跳转（注册表跳转除外）、HTML 导出（`docs/PRD.md:376`、`docs/PRD.md:382`、`docs/USER-GUIDE.md:219-221`）。
- **写操作拦截清单**（asInvoker 形态 100% 拦截并给出明确提示与原因）：卸载、残留清理、强制删除、批量操作、启动项启停/增删、安装追踪、服务/计划任务与 HKLM/受保护目录写入、注册表跳转（`docs/PRD.md:376`、`docs/PRD.md:382`、`docs/FAQ.md:89-92`）。
- `permission-banner` 常驻列出受限能力；点击「以管理员身份重新启动」后若策略禁止或再次被拒绝，横幅追加原因、不弹模态、不循环提权（`docs/USER-GUIDE.md:221`、`docs/FAQ.md:91`）。

### 5.2 D6：便携零例外硬约束

**裁决结论**：便携版主进程与提权子进程均不写 `HKCU`/`HKLM`、系统服务与计划任务；需管理员权限的动作（写 HKLM、删除系统目录/受保护目录、服务/驱动操作、Win7 托管启动项禁用）在便携模式下禁用并提示改用标准安装版；不引入 `/internal:apply-op` 系统提权写入路径（`docs/PRD.md:618`、`docs/TASKS.md:112`、`docs/USER-GUIDE.md:146-150`、`docs/USER-GUIDE.md:214-225`）。

- 同步口径：AC-12-1 为「便携版（含主进程与任何子进程）运行前后 `HKCU`/`HKLM` 注册表项、系统服务列表与计划任务列表的新增/修改差异为空」（`docs/PRD.md:362`）；AC-12-3 覆盖需服务入口与需管理员权限动作（`docs/PRD.md:364`）。
- 同步影响：FR-12 规则 1/2、FR-13 规则 2、NFR-03、Q-09 与 Q-10 的便携分支均已按零例外回写（`docs/PRD.md:356-357`、`docs/PRD.md:375`、`docs/PRD.md:448`、`docs/PRD.md:615-616`）；便携版启动项启停/增删禁用（`docs/USER-GUIDE.md:456`、`docs/FAQ.md:239`）。

### 5.3 D7：partial_path 处置与卸载器超时默认动作

| 议题 | 裁决结论与证据 |
| --- | --- |
| `partial_path` 处置（Q-13） | 强制 `partial_path` 项 `risk >= caution`（默认 `caution`，系统路径升 `critical`），生成 `CleanupItem{selected:false}` 允许人工核对后手动勾选并走等级 2/3 确认，不进入默认勾选集合；架构师与 QA 同步修订 `docs/DATA-MODEL.md` §4.2 与 `docs/QA-PLAN.md` XML 口径（`docs/PRD.md:619`、`docs/PRD.md:322`、`docs/PRD.md:326`、`docs/FAQ.md:221-226`） |
| 卸载器超时默认动作（Q-14） | 「不自动执行破坏性动作」：超时弹窗无默认聚焦破坏性按钮（对齐 NFR-04），用户未响应时暂停等待；「终止卸载器」为推荐项但不默认聚焦，转强制删除须显式选择；`WaitForInputIdle` 仅用于首帧记录、不改变超时策略；QA 固定测试配置 60s、倒计时可见（`docs/PRD.md:620`、`docs/PRD.md:198`、`docs/PRD.md:206`、`docs/FAQ.md:130-131`） |

### 5.4 D8：Q-04、Q-06、Q-07、Q-08

| 编号 | 裁决结论与回写目标 | 证据 |
| --- | --- | --- |
| Q-04 | `Batch Uninstall` 维持仅 Microsoft Store Apps，普通桌面应用批量统一走 `Batch Force Removal`，不扩展至普通桌面应用 | `docs/PRD.md:610`、`docs/TASKS.md:114` |
| Q-06 | GA 前取得代码签名证书；M1~M5 为未签名内部构建并附 sha256，QA B1 门禁断言改为「有签名构建时校验 `signtool verify`，未签名以 manifest 与 sha256 替代」 | `docs/PRD.md:612`、`docs/ROADMAP.md:186` |
| Q-07 | 维持人工审校：简中全量基线随 M1，繁中按台湾用语依术语表人工审校、英文人工审校，不直接采用机器翻译直出；缺失键回退简中并记 Debug | `docs/PRD.md:613`、`docs/ROADMAP.md:172` |
| Q-08 | 根 `VERSION` 为唯一来源；build 号优先 `BUILD_ID`、否则 UTC `yymmddhhmm`，仅注入展示层、不回写 `VERSION`；README 徽章/页脚与 CHANGELOG 随版本同步（本轮版本展示不变） | `docs/PRD.md:614`、`docs/TASKS.md:114` |

### 5.5 AC-05-2 与 AC-13-1~3 最终验收口径

| AC | 最终验收口径与证据 |
| --- | --- |
| AC-05-2 | **默认勾选集合严格等于 `safe && !locked` 集合**（受保护发布者与用户排除通过 `locked` 置位）；勾选 `caution`/`critical` 触发二次确认（`docs/PRD.md:227`、`docs/PRD.md:219-220`、`docs/QA-PLAN.md:451`、`docs/ROADMAP.md:141`） |
| AC-13-1 | 标准安装版启动即请求管理员权限（清单 `requireAdministrator`）；用户拒绝 UAC 时 Windows 不启动进程，不进入只读模式（`docs/PRD.md:381`、`docs/QA-PLAN.md:599`） |
| AC-13-2 | asInvoker 形态（便携版、非管理员组登录或策略禁止提权）下拒绝 UAC 或权限不足时进入只读模式：只读功能清单（浏览、搜索、排序、详情与跳转（注册表跳转除外）、HTML 导出）100% 可用；写操作拦截清单（卸载、残留清理、强制删除、批量操作、启动项启停/增删、安装追踪、服务/计划任务与 HKLM/受保护目录写入、注册表跳转）100% 拦截并有明确提示（`docs/PRD.md:382`、`docs/QA-PLAN.md:50`） |
| AC-13-3 | 权限不足场景下无任何静默失败，日志含错误码；权限错误统一映射「操作 + 受影响对象 + 错误码 + 建议动作」（`docs/PRD.md:383`、`docs/PRD.md:377`、`docs/QA-PLAN.md:601`） |

### 5.6 D2 与 D4 裁决记录及回写责任

| 裁决编号 | 结论与回写责任 | 证据 |
| --- | --- | --- |
| D2 | 修订 MSRV 至 1.99；由架构师与工程师同步工具链文档与 `Cargo.toml`（**已落地**：`rust-toolchain.toml` + `Cargo.toml` 的 `rust-version = "1.99"`，T01） | `docs/PRD.md:626`、`docs/TASKS.md:55`、`docs/TASKS.md:108` |
| D4 | 立即发布 Apache-2.0；本轮由工程师落 `LICENSE` 与 `Cargo.toml` 的 `license` 字段并同步 `README.md` 许可节，产品经理不创建 `LICENSE`（**已落地**：根 `LICENSE` Apache-2.0 全文 + 根与三 crate `license = "Apache-2.0"`，T03） | `docs/PRD.md:627`、`docs/TASKS.md:57`、`docs/TASKS.md:110`、`docs/ROADMAP.md:180` |

> 跨文档同步责任：`docs/ARCHITECTURE.md`、`docs/API-REFERENCE.md`、`docs/DATA-MODEL.md`、`docs/QA-PLAN.md`、`docs/UI-UX-SPEC.md`、`docs/CLI-REFERENCE.md`、`docs/PROJECT-KICKOFF.md` 与 `docs/TASKS.md` 的 D2/D3/D4/D11/D12 行由架构师与 QA 在本轮对齐；需求结论以 `docs/PRD.md` 为准（`docs/PRD.md:10`、`docs/PRD.md:630`）。


---

## 6. 技术栈与运行环境要求

> 权威来源：依赖版本与 feature 以 `docs/ARCHITECTURE.md` §15.1~§15.4 为准，本节只给实施期必须遵守的结论与判据；两者冲突时以 `docs/ARCHITECTURE.md` 为准并回补本节。

### 6.1 语言与工具链

| 项 | 要求 | 依据 |
| --- | --- | --- |
| 语言 | Rust，edition 2021，`resolver = "2"` | `docs/ARCHITECTURE.md` §15.3 |
| MSRV | **1.99**（用户裁决 **D2**，已回写 `docs/ARCHITECTURE.md` §15.2、`.github/CONTRIBUTING.md`、本节） | `docs/PRD.md` §8 D2；实测本机 `rustc 1.99.0` / `cargo 1.99.0` |
| 工具链固定 | `rust-toolchain.toml`：`channel = "1.99"`、`components = ["rustfmt", "clippy", "rust-src"]`、`targets = ["x86_64-pc-windows-msvc", "i686-pc-windows-msvc"]`、`profile = "minimal"` | `docs/ARCHITECTURE.md` §15.2 |
| 版本约束 | `Cargo.toml` 写 `rust-version = "1.99"`，与 `rust-toolchain.toml` 一致；CI 不执行 `rustup update` | 同上 |
| 许可 | `license = "Apache-2.0"`（用户裁决 **D4**）；根目录 `LICENSE` 由工程师落盘，本仓库不再使用 `LicenseRef-Proprietary` | `docs/PRD.md` §8 D4 |

### 6.2 关键依赖

| crate | 版本 | 归属 crate | 关键约束 |
| --- | --- | --- | --- |
| `eframe` | 0.38（实核 0.38.1） | app | `default-features = false`，`features = ["glow", "accesskit", "default_fonts", "links", "system_fonts"]`；**必须关闭默认 `wgpu`**（Win7 无 DX12/Vulkan 后端） |
| `egui_extras` | 与 egui 同版本线 | app | 表格与虚拟滚动辅助 |
| `windows` | 0.101（pin 并提交 `Cargo.lock`） | platform | 仅 platform 可依赖；feature 全集见 `docs/ARCHITECTURE.md` §15.1（T09 增列 `Win32_System_LibraryLoader`、`Win32_UI_HiDpi` 供 `GetProcAddress` 导出探测与 DPI 感知探测），缺 feature 按 `cargo check` 提示增删并回写 |
| `winreg` | 0.56 | platform | 注册表读写封装 |
| `rusqlite` | 0.44，`features = ["bundled"]` | **仅 app**（`DbActor`）；platform 可选依赖 + feature `sqlite = ["dep:rusqlite"]`（默认关闭） | **core 不依赖 `rusqlite`**（B-10/E-12）：core 经 `DbSink` 发 `DbRequest`；platform 侧 `apps_cache` SQLite 端（B-04）代码就位、运行待测，本机缺 `cl.exe`/Windows SDK 头文件时关闭以免阻断 `cargo check` |
| `serde` / `serde_json` | 1 | core / app | 配置、追踪 JSONL、导出中间结构 |
| `thiserror` | 2 | core | `CoreError` 唯一错误枚举（N-01，无 `PlatformError`） |
| `tracing` | 0.1 | 全部（T09 起 platform 显式声明） | 日志门面；**禁止 `println!`/`eprintln!` 作为日志**，降级告警经 `tracing::warn!` 输出 |
| `sha2` | 0.10 | core | `AppId`、`icon_cache_key`、备份文件名、`source_fingerprint` |
| `crossbeam-channel` | 0.5 | **仅 app** | 线程间事件通道；core 不依赖（core 用标准库回调/闭包） |
| `parking_lot` | 0.12 | app | 锁原语 |
| `tray-icon` / `muda` | `tray-icon 0.29` / `muda 0.22.3`（精确 pin） | app（`muda = { workspace = true }`） | M4 托盘与菜单；根 `Cargo.toml` 锁定 `muda = "0.22.3"`（与 `tray-icon 0.29` 传递版本一致），app 以 workspace 继承引用防版本漂移 |
| `embed-resource` | 3 | app（build-dependencies） | 嵌入 `.rc` 与双 manifest |
| `egui_kittest` | 0.38 | app（**dev-dependency**） | 仅测试用途，不得进入发布产物；M1~M2 在 CI 非阻断（`docs/QA-PLAN.md` §3.6）；**落地实测 feature 为 `["eframe"]`**（0.38.1 无 `accesskit` feature，`docs/ARCHITECTURE.md` §15.1） |

依赖红线：不引入 `tokio`/`async-std`、不引入任何 WebView 或 JS 运行时、不引入网络客户端、不引入 `unsafe` 封装他人代码的扩展 crate。新增依赖须先过 GATE-06（`cargo deny check`）与 GATE-07（`cargo audit`）。**M1 落地偏差（工程师执行，架构师复核）**：工作区依赖写成精确小版本（`eframe 0.38.1`、`windows 0.101.0`、`winreg 0.56.0`、`rusqlite 0.44.0`、`muda 0.22.3`、`sha2 0.10.9`）并由 `Cargo.lock` 锁定；`edition = "2021"` + `resolver = "2"`；`egui_kittest` 记为 `["eframe"]`；`deny.toml` 白名单补 `OFL-1.1` 与 `Ubuntu-font-1.0`（`epaint_default_fonts` 字体）；详见 `docs/ARCHITECTURE.md` §15.1 与 `docs/STATE.md` §3 第 4 条。**T09 补充落地**：platform 新增 `[dev-dependencies] uninstaller-core`（`features = ["test-support"]`），供 L2 契约测试复用 core 共享断言；ADR-010 十二项运行时探测清单（`registry_uninstall`、`msi`、`store_apps`、`startup_approved`、`etw_modern`/`nt_kernel_logger`、`task_scheduler`、`restart_manager`、`nested_job`、`per_monitor_dpi`、`elevated`、`read_only`）与 `muda 0.22.3` pin 结论已同步 `docs/ARCHITECTURE.md` §15.1 与 §6 映射表，**探测代码就位、运行实测待补（带 Windows SDK 环境产生实测值，不得记为通过）**。

### 6.3 构建与打包工具

| 工具 | 用途 | 要求 |
| --- | --- | --- |
| MSVC 生成工具 + Windows SDK | 链接 `windows`/`rusqlite bundled` 与资源编译 | 需 `link.exe`、`kernel32.lib` 等导入库与 `rc.exe`（`embed-resource` 依赖） |
| `.cargo/config.toml` | `-C target-feature=+crt-static`（Win7 兼容，静态 CRT） | 写死在仓库内，不用 `RUSTFLAGS` 环境变量 |
| Inno Setup | 安装包（M5） | M1 **不包含** `installer/installer.iss`（D12，随 T21 落地） |
| Git | 版本与提交规范 | 提交信息遵循 `.github/CONTRIBUTING.md` §6（`<type>: <description>`） |
| SBOM 归档 | `cargo cyclonedx` 产出 | **归档到 `/reports/sbom/<crate>.cdx.json`**（`/reports/` 已在 `.gitignore`，属长期产物、不入库）；GATE-08 判定归档齐全（`docs/QA-PLAN.md` §3.2） |

### 6.4 运行环境与兼容基线

| 项 | 基线 | 说明 |
| --- | --- | --- |
| 目标系统 | Windows 10 x64 为开发与验收基线；Win8.1 / Win7 SP1 为兼容目标 | Win7 覆盖 SP1 实机与 RDP 会话，能力缺失走降级并登记（`docs/QA-PLAN.md` §4） |
| 架构 | `x86_64-pc-windows-msvc`（B1/B3）、`i686-pc-windows-msvc`（B2/B4） | `aarch64` 列为 P3，不进入 M1 门禁 |
| 渲染 | OpenGL ≥ 2.0（`glow`） | GL 1.1 环境进入独立错误界面（R-13 降级），不白屏、不静默退出 |
| 分发形态 | 安装版（`requireAdministrator`）与便携版（`asInvoker` + `portable.flag`） | 两条构建配置，参数集相同、能力不同（D5/D6） |
| 外部服务 | 无 | 无网络、无账号、无遥测；单实例通信用命名管道 |

### 6.5 本机实测环境与就绪判据

**架构师实测（2026-12-30）与架构师复核（2026-12-31），同一台 Windows 开发机**：

| 项 | 实测结果 | 对 M1 的影响 |
| --- | --- | --- |
| 工具链 | `rustc 1.99.0`、`cargo 1.99.0` | 满足 D2 的 MSRV 1.99 |
| 已安装目标 | 含 `x86_64-pc-windows-msvc`、`x86_64-pc-windows-gnu`；**缺 `i686-pc-windows-msvc`** | B2/B4（32 位）暂不可构建，需 `rustup target add i686-pc-windows-msvc` |
| 覆盖率与合规工具 | `cargo llvm-cov`、`cargo deny`、`cargo audit`、`cargo cyclonedx` **均未安装** | 按 **D3** 处理：先尝试安装，失败则按 `docs/QA-PLAN.md` §3.2 书面降级，不得静默跳过 |
| 网络 | `crates.io` 可达 | 依赖拉取与工具安装可行（构建期 `build.rs` 仍禁止网络访问） |
| 链接器 | 两套 MSVC 工具集：VS 2022 BuildTools `14.44.35207`（`C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\`）与 VS 18 Community `14.52.37025`（`E:\Program Files\Microsoft Visual Studio\18\Community\VC\Tools\MSVC\`），均含 `link.exe` | 具备 MSVC 链接器；但缺 Windows SDK 时 msvc 目标仍无法完成链接 |
| Windows SDK | **缺失**：`Windows Kits` 下无 `10`（`8.1` 仅有 `References`），无 `kernel32.lib`、`rc.exe`/`mt.exe`；PATH 上无 `dlltool.exe` | `x86_64-pc-windows-msvc` 链接失败（B1~B4）；GNU host 下 `cargo test --workspace` 在编译 `windows-result`/`windows-strings`/`windows-core` 时因缺 `dlltool` 退出 101；需先安装 Windows SDK 才能完成 B1~B4 |

**M1 开工就绪判据（工程师首日自检）**：

1. `rustup show` 显示 `1.99`，`rustup target list --installed` 同时含 `x86_64-pc-windows-msvc` 与 `i686-pc-windows-msvc`；
2. `cargo fmt --version`、`cargo clippy --version` 可用（GATE-01/02 可执行）；
3. `cargo deny`、`cargo audit`、`cargo cyclonedx`、`cargo llvm-cov` 四条命令均返回版本号，或已按 D3 书面记录降级；
4. `cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc` 能完成链接（需 Windows SDK 就位），或已把 SDK 缺失写入 `docs/STATE.md` 已知坑并说明替代验证方式；
5. 上述任一项未满足时，在 `docs/STATE.md` 记录实测输出与影响，**不得**在门禁报告中记为通过。

**首批落码实测（工程师，2026-12-31，详见 `docs/STATE.md` §2~§3）**：T01/T02/T03 已落地（1.99 工具链 + `i686-pc-windows-msvc` 目标、四件门禁工具经 GitHub Release 预编译二进制装齐、根 `LICENSE` Apache-2.0）；`cargo fmt`/`clippy`（GNU + `rust-lld` 下）通过、`cargo test -p uninstaller-core` → 61 passed / 0 failed、`cargo deny --offline check` 与 `cargo audit --no-fetch` 退出 0；仍受阻：B1~B4 链接与 `cargo test --workspace`（缺 Windows SDK：`kernel32.lib`/`rc.exe`）、GATE-04 覆盖率（`cargo llvm-cov` 报 `can't find crate for profiler_builtins`，已按 `docs/QA-PLAN.md` §3.2 降级顺序 ③ 书面回写）。**架构师复核（2026-12-31，默认环境 `1.99-x86_64-pc-windows-gnu`）**：`cargo check --workspace` 退出 0（`build.rs` 打印资源编译跳过 warning）；`cargo test --workspace` 与 `cargo build -p uninstaller-app` 均退出 101（`error calling dlltool 'dlltool.exe': program not found`，失败发生在 `windows-result`/`windows-strings`/`windows-core` 的编译环节）；**GATE-04 覆盖率受阻未验证（`E0463` `profiler_builtins`），延后到具备可插桩工具链的环境执行，不得记为通过**。

---

## 7. 代码风格与目录结构约定

### 7.1 工作区与目录树

三 crate 工作区（`uninstaller-driver` 为 P3 条件能力，`exclude` 于默认构建）：

```text
Cargo.toml                       # [workspace] + [workspace.package] + lints
rust-toolchain.toml              # channel = "1.99"
.cargo/config.toml               # +crt-static
deny.toml                        # 许可证与公告白名单
VERSION                          # 版本唯一来源（0.1.0）
LICENSE                          # Apache-2.0（D4，由工程师落盘）
crates/
  uninstaller-core/              # 纯逻辑：不 use windows、不依赖 rusqlite、禁止 unsafe
    src/{types,search,policy,plan,session,export,i18n,config,logging,errors,provider}/
    src/services/{mod,scan,residue,orchestrator,trace,startup}.rs
    src/db/mod.rs                # DbRequest / DbReply / DbSink（core 侧存储抽象）
  uninstaller-platform/          # 唯一允许调用 Win32 的 crate；实现 core 定义的 trait
    src/{registry,msi,appx,icons,process,exec,service,shell,scheduler,etw,startup,ops,capabilities,win}/
  uninstaller-app/               # 二进制 rust-uninstaller：UI、CLI、单实例、托盘、DbActor
    src/{app.rs,cli.rs,single_instance.rs,tray.rs,state/*,ui/**}
    src/state/db_actor.rs        # 独占 rusqlite::Connection 的数据库线程（实现 DbSink）
    build.rs                     # 版本比对、build 号注入、manifest 与 rc 嵌入
resources/                       # app.manifest（requireAdministrator）/ app.portable.manifest（asInvoker）
assets/                          # app.ico（自研，clean-room）
```

模块清单与「模块 → 文件」映射见 `docs/ARCHITECTURE.md` §3、§4.2、§15.7 与 `docs/API-REFERENCE.md` §8，不再另立目录约定。

### 7.2 分层与依赖方向

- **Cargo 依赖**：`uninstaller-platform` → `uninstaller-core`（实现 core 定义的 trait 并复用 `CoreError`）；`uninstaller-app` → `uninstaller-core` 与 `uninstaller-app` → `uninstaller-platform`（装配期构造 `WindowsProvider` 注入 core 服务）；**core 不依赖 platform / app**。
- **运行期调用**：UI/编排 → core 服务 → `PlatformProvider`（trait）→ platform 实现；写操作唯一路径为 `PolicyGateway.precheck` → `ProtectedOps` → `Audit`。
- **硬约束**：core 不得 `use windows::*`、不得出现 `unsafe`、不得依赖 `rusqlite` 或 `crossbeam-channel`；platform 不得反向依赖 app；app 不得绕过策略网关直接写文件系统/注册表。

### 7.3 命名规范

| 类型 | 规范 | 示例 |
| --- | --- | --- |
| crate / 模块 / 文件 | `snake_case`，文件名与模块同名 | `uninstaller-core`、`pending_delete.rs` |
| 类型 / trait / 枚举 | `UpperCamelCase` | `CleanupItem`、`PlatformProvider`、`RiskLevel` |
| 函数 / 方法 / 字段 / 局部变量 | `snake_case` | `build_plan`、`size_bytes` |
| 常量 / 静态量 | `SCREAMING_SNAKE_CASE` | `MAX_BATCH_ITEMS` |
| 序列化枚举值 | `snake_case` 字符串（稳定，不随重命名漂移） | `"safe"` / `"caution"` / `"critical"` |
| 语义化 UI id | kebab-case，集中在 `ui/ids.rs` | `app-list`、`app-version-footer` |
| i18n 键 | `<域>.<对象>.<动作或状态>`，全小写下划线分段 | `error.policy.backup_failed` |
| 测试函数 | `snake_case` + 行为描述 | `default_selection_excludes_locked_items` |

### 7.4 文件规模与拆分

- **单个源代码文件不超过 200 行**（硬阈值，`.github/CONTRIBUTING.md` 与项目规则一致）；超限按职责拆分：UI 组件拆子模块（`parts.rs` / `widgets/*`），逻辑文件把纯函数、校验器、常量提取到独立模块，主文件只保留编排。
- 拆分**不改变导出契约**（`pub use` 重导出保持对外路径稳定）；只增文件、不新增 crate 边界。
- 文档（`.md`）不受 200 行限制；测试文件同样受 200 行约束。
- `services/*.rs` 超限时按 §15.7 服务载体约定在同一目录内加后缀拆分。

### 7.5 格式化、静态检查与安全红线

| 项 | 要求 | 门禁 |
| --- | --- | --- |
| 格式化 | `cargo fmt --all`（仓库不做自定义 `rustfmt.toml` 覆盖） | GATE-01 |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings`；workspace lints：`unsafe_op_in_unsafe_fn = "deny"`、`missing_docs = "warn"`、`unwrap_used`/`undocumented_unsafe_blocks` 为 deny 级 | GATE-02 |
| 覆盖率 | `uninstaller-core` 行覆盖率 ≥80%（阻断，GATE-04）；platform ≥60%、app ≥40% 只记趋势（GATE-05） | GATE-04/05 |
| 依赖合规 | `cargo deny check`（许可证白名单 + 公告）、`cargo audit`、`cargo cyclonedx`（SBOM） | GATE-06/07/08 |
| `unsafe` | **core 禁止 `unsafe`**；platform 中每个 `unsafe` 块必须有文档注释写明对应 Win32 API 名与安全性前提 | GATE-02 |
| 日志 | 统一 `tracing`；**禁止 `println!`/`eprintln!` 作为日志输出**；禁止 `dbg!`、`unwrap()`（测试除外） | GATE-02 评审 |
| 密钥与隐私 | 代码与日志不得出现凭据、令牌、许可证密钥；命令参数按 `docs/DATA-MODEL.md` §4.4 脱敏；禁止窗口标题入日志 | 评审 + TC-LOG 用例 |
| 网络 | `build.rs` 与运行时均不得发起网络请求（用户显式触发的浏览器跳转除外） | GATE-02 评审 + TC-CLI-007 |

### 7.6 语义化 id 与注释约定

- 所有语义化 id 定义在 `crates/uninstaller-app/src/ui/ids.rs`（唯一登记处），命名 kebab-case，与 `docs/UI-UX-SPEC.md` §10 的 33 个 id 一一对应；同一界面元素的 id 不得复用（`app-version` 与 `app-version-footer` 必须不同）。
- 主要容器、按钮、列表、对话框均需挂 id，供 `egui_kittest` 查询型断言与 AccessKit 使用；禁止 `div1`/`box1` 之类无意义命名。
- 关键逻辑（策略判定、默认勾选、哈希与指纹、超时与重试、路径规范化）必须有**中文注释**说明「为什么」；`pub` 项需文档注释（`cargo doc` 零告警）。
- 每个源文件头部标注路径与版本号注释（`// crates/uninstaller-core/src/policy/risk.rs v0.1.0`），版本随 `VERSION` 同步，仅改动的文件需更新。

---

## 8. 接口、数据模型与异常处理要求

### 8.1 trait 与接口清单

接口签名以 `docs/ARCHITECTURE.md` §7.1 与 `docs/API-REFERENCE.md` §3.1 **逐字一致**为准（同一份签名两处同步维护），本节只列实施期要点：

| 接口 | 归属 | 实施要点 |
| --- | --- | --- |
| `PlatformProvider` | core（trait）/ platform（实现） | `capabilities(&self) -> PlatformCapabilities`、`clock(&self) -> &dyn Clock`、`paths(&self) -> SystemPaths`；能力判定以探测为准，不得比较版本号字符串（ADR-010） |
| `AppSourceProvider` | 同上 | `scan_registry_views`、`scan_msi_products`、`scan_store_packages(&self) -> StoreScanOutcome`（降级信息在结果字段中，不返回假成功空列表） |
| `IconProvider` / `ProcessProvider` / `CommandRunner` | 同上 | 图标懒加载与 64MB LRU；占用检测优先 Restart Manager；外部进程必须经 Job Object（`CREATE_SUSPENDED` → Assign → Resume） |
| `ProtectedOps` | 同上 | 12 个写方法，入参只能是 `SafePath` / `SafeRegKey`（纯词法新类型，构造即规范化与词法白名单判定、不做 I/O）；I/O 复核在 platform 执行端每次写前完成 |
| `ServiceProvider` / `ComProvider` / `ShellProvider` / `SchedulerProvider` | 同上 | 仅枚举与查询，**不产生任何写入** |
| `TraceProvider` | 同上 | 会话冲突不得静默降级；Win8+ 换名重试 2 次后降级「无追踪」，Win7 `NT Kernel Logger` 独占会话不重试 |
| `ElevationProvider` | 同上 | 只有 `elevation_state` 与 `relaunch_elevated`；**无 `run_elevated_op`**（D6 废除 `/internal:apply-op`） |
| `DbSink` | core（trait）/ app（`DbActor` 实现） | `enqueue(&self, req: DbRequest) -> Result<(), CoreError>`、`flush(&self) -> Result<(), CoreError>`；core 不依赖 `rusqlite` |
| `TraceEnhancer` | P3 条件能力 | minifilter 增强；未签名/未验证时**不加载**，直接回退 ETW |

**错误约定（N-01）**：所有 trait 方法返回 `Result<T, CoreError>`，不设 `PlatformError`；可降级的数据源返回结果结构体。

### 8.2 数据模型与存储要点

- 核心类型（`InstalledApp`、`CleanupItem`、`TraceRecord`、`UninstallSession`、`PendingDeleteEntry`、`AppConfig` 等）字段级定义以 `docs/DATA-MODEL.md` §2 为准；枚举序列化值用 `snake_case` 字符串且发布后不改。
- **默认勾选**：`selected = (risk == safe) && !locked && !matched_protected_publisher && !matched_user_exclusion`；`locked == true` 为禁止级（不可勾选、不可执行）；等级 3 确认只适用 `critical && !locked`（D7 / B-05，权威表在 `docs/DATA-MODEL.md` §3.3、§3.4）。
- **`partial_path`**：`resolved = false` 的追踪项不作为默认勾选，但以 `CleanupItem{selected:false}`、`risk >= caution` 进入清理清单，人工勾选后按等级 2/3 确认（D7）。
- **DDL**：`PRAGMA user_version = 1`；`apps_cache` 与 `startup_cache` 必须含 `source_fingerprint TEXT NOT NULL`（来源指纹，`sha256` 前 16 位十六进制）；缓存写入使用 `INSERT … ON CONFLICT(id) DO UPDATE SET …`（避免 DELETE+INSERT 读空窗），其他状态表可用 `INSERT OR REPLACE` 保持幂等；`busy_timeout = 5000`、WAL 不可用时回退 `DELETE` 并记 Info。
- **追踪留存**：JSONL（`trace\<session_id>.jsonl`，每行一条 `TraceRecord`）+ SQLite 批量事务（追踪 500 条/批、日志 200 条/批）。
- **迁移**：`config.schema_version` 与 `PRAGMA user_version` 互为校验；迁移在单事务内顺序执行，失败回滚并降级只读。
- **名称归一化口径（架构师裁定，2026-12-31）**：`normalize_name` 固定为「去零宽字符 → 全角转半角 → 去控制字符（含 `U+001F`）→ 折叠连续空白 → trim → 小写」，**本轮不做完整 NFKC、不新增 `unicode-normalization` 依赖**（边界与依据见 `docs/ARCHITECTURE.md` §15.4；连字/带圈数字/半角片假名等兼容分解不覆盖）；去重键 `(规范化名称, 发布者, 锚点)` 与模糊匹配共用同一归一化函数。

### 8.3 错误层级、错误码与日志字段

- **错误层级**：`CoreError` 为唯一错误枚举，变体为 `ConfigError` / `ScanError` / `PolicyError` / `ExecError` / `OpError` / `ExportError`；每个错误携带 `code`（稳定字符串 + 十六进制原值）、`op`、`target`、`hint`。
- **错误码**：稳定字符串形如 `config.parse_failed`、`scan.source_degraded`、`scan.store_unsupported`、`policy.protected_hit`、`policy.path_traversal`、`policy.backup_failed`、`policy.excluded_by_user`、`op.access_denied`、`op.sharing_violation`、`op.not_found`、`op.service_running`、`op.cancelled`、`op.unsupported_os`；完整表与 i18n 键见 `docs/ARCHITECTURE.md` §15.6 与 `docs/API-REFERENCE.md` §6.2。错误码是日志与详情区的检索键，**不作为界面主文案**（界面展示「操作 + 对象 + 人话说明 + 建议动作」）。
- **日志字段**：结构化字段固定为 `task` / `op` / `target` / `result` / `code` / `session`（可追加业务字段）；级别默认 Info；脱敏在写盘前完成；保留最近 10 个会话文件。
- **退出码**：CLI 为「0 = 成功、非 0 = 失败」，具体取值集合在 M4 实现固化后回写 `docs/CLI-REFERENCE.md` §1.3，**在此之前任何文档与脚本不得引用具体数值**。
- **禁止静默失败**：每次「尝试」都必须产生带 `result` 与（失败时）`code` 的日志条目；`result=failure` 而 `code=null` 视为缺陷（TC-PERM-007 审计项）。

### 8.4 超时、降级与部分失败策略

| 场景 | 策略 | 依据 |
| --- | --- | --- |
| 卸载器超时 | 默认 600s（`AppConfig.timeouts.uninstaller_secs`）；剩余 30s 起显示倒计时；超时进入 `NeedsDecision(Timeout)`，**默认动作是「暂停等待用户选择」**，破坏性选项不默认聚焦，不自动终止、不自动转强制删除（D7） | `docs/PRD.md` FR-04、AC-04-2 |
| 卸载器非 0 退出 | 不以退出码单独判定成功；继续残留扫描，残留减少时提示部分完成 | `docs/PRD.md` FR-04 异常分支、R-03 |
| 数据源降级 | 单个来源超时/解析失败 → `ScanEvent::SourceDegraded` + `scan.source_degraded`，其余来源先展示、异步补齐 | `docs/ARCHITECTURE.md` §9.1 |
| ETW 会话冲突 | Win8+ 现代提供者换名重试 2 次后降级「无追踪」；Win7 `NT Kernel Logger` 独占会话不重试，明示「当前系统上追踪不可用（会话被占用）」并记 `E_ALREADY_EXISTS`（N-05） | `docs/ARCHITECTURE.md` §6.7 |
| 权限不足 | 标准安装版拒绝 UAC → 进程不被创建；asInvoker 形态 → 只读降级，写操作 100% 拦截且有原因（D5） | `docs/PRD.md` AC-13-1~AC-13-2 |
| 便携模式受限动作 | 禁用并提示「该操作需要管理员权限，请改用标准安装版」；不注册 `PendingDeleteCleanup` 计划任务、不使用 `MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`（D6 零例外） | `docs/PRD.md` AC-12-1、FR-12 |
| 部分失败 | 单项失败不中断批次：跳过该项并记 `result=failure` + `code`，结束时以 `TaskSummary`（成功/失败/跳过/需重启）汇总；`failed-access-denied` 走延迟删除登记 | `docs/ARCHITECTURE.md` §9.2 |
| 取消 | 协作式取消（`CancelToken`）：不再发起新动作，已启动动作按用户选择处理，已完成动作写入摘要 | `docs/PRD.md` AC-04-4 |
| 数据库异常 | 库损坏 → 重命名旧文件后重建；`user_version` 高于程序支持 → 只读打开并提示，不破坏文件 | `docs/DATA-MODEL.md` §6.1 |

### 8.5 配置与数据路径

- **安装模式**：`config.json` 在 `%APPDATA%\rust-uninstaller\`；日志/缓存/备份/导出在 `%LOCALAPPDATA%\rust-uninstaller\`（`logs\`、`cache.db`、`backups\<session>\`、`quarantine\<session>\`、`exports\`）。
- **便携模式**：全部数据根为 `<exe_dir>\data\`，判据为同级存在 `portable.flag`（或 `<exe_dir>\data` 存在且进程为 `asInvoker`）；配置内**不落任何绝对路径**（ADR-004），换盘符后偏好保留。
- 数据根不可写时以只读运行，`portable-status-bar` / `permission-banner` 明示「设置变更不会保存」，不崩溃、不静默丢弃。

---

## 9. 各阶段交付物与验收标准

### 9.1 M1 任务与验收判据

M1（v0.2.0）任务清单以 `docs/TASKS.md` §2 为准，下表给出实施视角的**交付物与验收判据**（判据即「完成定义」，未满足不得标记完成）：

| 任务 | 交付物（关键文件） | 验收判据 |
| --- | --- | --- |
| T01 工具链 1.99 | `rust-toolchain.toml`、`Cargo.toml` 的 `rust-version` | `rustup show` 为 1.99；三处文档（`docs/ARCHITECTURE.md` §15.2、`.github/CONTRIBUTING.md`、本文 §6.1）口径一致（**已完成**，`docs/TASKS.md:55`） |
| T02 门禁工具与降级 | `deny.toml`、CI 配置、降级记录 | 四个工具返回版本号；（**已完成**：四工具由预编译二进制装齐，覆盖率按 D3 降级 ③ 回写，`docs/TASKS.md:56`） |
| T03 许可落地 | `LICENSE`（Apache-2.0）、`Cargo.toml` 的 `license` | 根 `LICENSE` 存在且与 `Cargo.toml`、`README.md` 许可节一致（**已完成**：根 `LICENSE` 与根/三 crate `license = "Apache-2.0"`，`docs/TASKS.md:57`） |
| T04 QA 门禁对齐 | `docs/QA-PLAN.md` §1.1、§3.2、§3.3 | `grep -n "GATE-09" docs/QA-PLAN.md` 只命中「不设 GATE-09」的说明句；QG-01~QG-08 门禁位置与语义一致（**架构师已完成**） |
| T05 需求裁决回写 | `docs/PRD.md` §8、本文 §0~§5 | Q-01~Q-14 全部已裁决（**产品经理已完成**） |
| T06 架构解阻 | `docs/ARCHITECTURE.md` §6.6/§7.1/§7.2/§8/§15、`docs/API-REFERENCE.md` §3/§4、`docs/DATA-MODEL.md` §3.3/§6.1 | 签名逐字一致、类图指向 `DbSink`、`apps_cache` 含 `source_fingerprint` 且 UPSERT、core 不依赖 `rusqlite`、无 `critical && locked` 等级 3 矛盾（**架构师已完成**） |
| T07 工作区与构建骨架 | 根 `Cargo.toml`、三个 crate 的 `Cargo.toml`、`build.rs`、双 manifest、`assets/app.ico`、`deny.toml`、`.cargo/config.toml` | B1~B4 构建退出码 0；**B5 必须失败**；B6 版本一致性断言通过；（**代码完成、判据受阻**：B1~B4 待 Windows SDK，`docs/TASKS.md:76`、`docs/STATE.md` §3 第 1 条） |
| T08 core 规则基座 | `types`、`errors`、`config`、`i18n`、`policy`、`search`、`db/mod.rs` | `cargo test -p uninstaller-core` 全绿；`cargo llvm-cov -p uninstaller-core --fail-under-lines 80` 达标；`crates/uninstaller-core/src` 无 `unsafe`；（**代码完成、GATE-04 受阻**：61 单测全绿，覆盖率待 SDK 环境补测，`docs/TASKS.md:77`） |
| T09 platform 数据源与能力 | `registry`、`msi`、`appx`、`capabilities`、`win/*` | `cargo check -p uninstaller-platform --target x86_64-pc-windows-msvc` 退出码 0；feature 增列与依赖实测结论回写 `docs/ARCHITECTURE.md` §15.1/§15.2/§6 与本文 §6.2（ADR-010 十二项运行时探测代码就位、运行实测待补）；契约测试同一套断言跑 `WindowsProvider` 与 `FakePlatformProvider`（platform 端代码就位、未运行）；**并承接 D7 的 `partial_path` 落位**：`partial_path → risk >= caution`、默认 `selected:false` 的记录在扫描/记录解析阶段构造 `CleanupItem` 时写入（**不在 T08 core 规则基座补字段**），对应 TC 已由 QA 在 `docs/QA-PLAN.md` §6.5 登记为 `TC-LEFTOVER-013`（`docs/TASKS.md:78-79`） |
| T10 扫描与去重 | `services/scan.rs`、去重与 `AppId`、大小估算 | AC-01-2（四类分组计数之和 = 去重后条目总数；同应用跨视图仅 1 行且来源标签数正确）、AC-01-4（损坏键仅 Warn + 降级标记，扫描完成率 100%）；阶段 A 万级条目 P95 ≤3s；**D7 落位**：`partial_path` 项在扫描阶段按 `risk >= caution` 且 `selected:false` 生成 `CleanupItem`（落位归属 T09/T10，T08 不补字段），**已登记 TC**：`resolved=false` 的记录产出 `risk >= caution`/`selected=false` 的 `CleanupItem` 且不计入 `totals.selected`（QA 已在 `docs/QA-PLAN.md` §6.5 登记为 `TC-LEFTOVER-013`） |
| T11 搜索、排序与筛选记忆 | `search/*`、排序状态持久化 | AC-02-1~AC-02-4；搜索响应 ≤100ms |
| T12 egui 骨架与列表 UI | `app.rs`、`ui/*`、`ui/ids.rs` | 首屏可交互；`ui/ids.rs` 覆盖 M1 相关语义 id 且 `app-version` 与 `app-version-footer` 不重复；kittest 查询型断言通过（非阻断） |
| T13 详情、跳转与 UAC 框架 | `ui/app_detail.rs`、`permission-banner`、`ElevationProvider` 实现 | AC-03-1~AC-03-3；AC-13-1~AC-13-3 按 D5 口径通过；权限失败日志含稳定错误码 |
| T14 简中文案基线 | `i18n/catalog_zh_cn*.rs`、`ui/theme` 常量 | 界面无硬编码文案；缺失键回退 `zh-CN` 记 Debug、非法语言枚举回退记 Warn（`config.language_invalid`） |
| T15 Win7/RDP/GL 早检 | GL 能力探测与独立错误界面 | ENV-01~ENV-04 各一份记录；GL < 2.0 进入独立错误界面并给出三项建议；**外部依赖 D11** |
| T16 M1 出口门禁 | 门禁报告、性能基线报告 | 下表 §9.2/§9.3 全部成立；无 S1/S2 未关闭 |

### 9.2 M1 门禁与构建矩阵

**PR 门禁（`docs/QA-PLAN.md` §3.2，编号唯一）**：

| 门禁 | 命令 | 判定 |
| --- | --- | --- |
| GATE-01 | `cargo fmt --all -- --check` | 退出码 0 |
| GATE-02 | `cargo clippy --workspace --all-targets -- -D warnings` | 退出码 0 |
| GATE-03 | `cargo test --workspace` | 全绿（`#[ignore]`/平台排除行数 >15% 需架构师书面确认） |
| GATE-04 | `cargo llvm-cov -p uninstaller-core --fail-under-lines 80` | **阻断**：核心行覆盖率 ≥80% |
| GATE-05 | `cargo llvm-cov -p uninstaller-platform --fail-under-lines 60`、`-p uninstaller-app --fail-under-lines 40` | **趋势，不阻断**（`continue-on-error: true`，归档 lcov） |
| GATE-06 | `cargo deny check` | 许可证与公告合规 |
| GATE-07 | `cargo audit` | 无已知漏洞或有经批准缓解说明 |
| GATE-08 | `cargo cyclonedx` + 归档 `Cargo.lock`/exe/sha256 | 归档齐全、版本与 `VERSION` 一致 |

**构建矩阵（`docs/QA-PLAN.md` §3.3）**：B1（x86_64 安装版）、B2（i686 安装版）、B3（x86_64 便携版）、B4（i686 便携版）各产出 exe + sha256；**B5 反向用例必须失败**（同时开启 `manifest-installed` 与 `manifest-portable` 时 `build.rs` 终止构建）；B6 校验 `VERSION` = `[workspace.package].version` = `APP_VERSION`。签名断言按 **Q-06**：M1~M5 未签名，以 manifest 校验 + sha256 归档替代；GA 前启用 `signtool verify /pa /v`。

### 9.3 M1 出口判据与外部依赖

1. GATE-01~GATE-08 全绿（或按 D3 有书面降级记录）；B1~B4 通过、**B5 失败**、B6 一致；
2. AC-01-1~AC-01-4、AC-02-1~AC-02-4、AC-03-1~AC-03-3、AC-13-1~AC-13-3 全部通过（D5 口径：AC-13-1 维持 `requireAdministrator`，AC-13-2 限定 asInvoker 形态）；
3. 性能基线建立：`apps_cache` 命中冷启动至首屏 P95 ≤2s、阶段 A 万级条目 P95 ≤3s、首次无缓存实测值写入基准报告（`docs/QA-PLAN.md` §6.18）；
4. 兼容矩阵首轮冒烟（Win7 SP1 / Win8.1 / Win10 / Win11）通过并登记降级项；
5. 无 S1/S2 未关闭；`docs/QA-PLAN.md` §1.2 的 7 条 S1 红线零命中；
6. **外部依赖（D11）**：ENV-01/02/03/05/06/07/08/09 的快照 VM 与 Win7 实机若在本轮缺失，对应格必须在门禁报告中标注「外部环境未验证（D11 已知坑）」，写入 `docs/STATE.md`，**不得记为通过**；
7. M1 不包含 `installer/installer.iss`（**D12**，随 M5 的 T21 落地）；M1 交付物是可执行产物 + 构建矩阵校验值，不含安装包。

### 9.4 M2~M6 移交判据

| 里程碑 | 版本 | 范围（FR） | 退出判据（详见 `docs/QA-PLAN.md` §8.1 与 `docs/ROADMAP.md` §3） |
| --- | --- | --- | --- |
| M1 | v0.2.0 | FR-01/02/03/13 | 见 §9.3 |
| M2 | v0.3.0 | FR-04、FR-05 | AC-04-1~4、AC-05-1~5；默认勾选严格等于 `safe && !locked`；超时/权限不足/占用/损坏卸载器四类异常有提示与日志；延迟删除重启后可复核；受保护项指纹零变化 |
| M3 | v0.4.0 | FR-06、FR-07、FR-08 | AC-06-1~4、AC-07-1~4、AC-08-1~4；批量合并计数准确；导出无卸载命令明文；`egui_kittest` 是否升级为阻断的评审结论落盘 |
| M4 | v0.5.0 | FR-11、FR-10、FR-14 三参数 | AC-10-1~4、AC-11-1~5；ETW 降级不崩溃；`/uninstall_service` 幂等；Win7 托盘结论已出 |
| M5 | v0.6.0 | FR-09、FR-12、FR-14 | AC-09-1~4、AC-12-1~4、AC-14-1~4；便携零系统写入差异为空；换盘符偏好保留；`installer/installer.iss`（T21）与两条构建配置在 Win7~11 矩阵可安装/可运行 |
| M6 | v1.0.0 | GA | 全部 P0 与 GA 范围 P1/P2 验收标准 100% 通过；无 S1/S2；GA 前完成代码签名（Q-06）；`docs/QA-PLAN.md` §8.2 的 13 项 GA 检查清单逐项签署 |

---

## 10. 实施顺序与依赖图

### 10.1 任务依赖图

```mermaid
graph TD
    T01["T01 工具链 1.99（已完成）"] --> T07
    T02["T02 门禁工具与降级（已完成）"] --> T07
    T03["T03 LICENSE Apache-2.0（已完成）"] --> T07
    T05["T05 需求裁决回写（已完成）"] --> T13
    T06["T06 架构解阻三文档同步（已完成）"] --> T07
    T06 --> T08
    T04["T04 QA 门禁对齐（已完成）"]
    T07["T07 工作区与构建骨架（代码完成，判据受阻）"] --> T08["T08 core 规则基座（代码完成，GATE-04 受阻）"]
    T08 --> T09["T09 platform 数据源与能力层"]
    T09 --> T10["T10 扫描与去重"]
    T08 --> T11["T11 搜索排序与筛选记忆"]
    T10 --> T11
    T07 --> T12["T12 egui 骨架与列表 UI"]
    T08 --> T12
    T05 --> T13["T13 详情跳转与 UAC 框架"]
    T12 --> T13
    T08 --> T14["T14 简中文案基线"]
    T12 --> T14
    T07 --> T15["T15 Win7/RDP/GL 早检（外部依赖 D11）"]
    T10 --> T16["T16 M1 出口门禁"]
    T11 --> T16
    T12 --> T16
    T13 --> T16
    T14 --> T16
    T15 --> T16
```

**关键路径**：`T01/T02/T06 → T07 → T08 → T09 → T10 → T11/T13 → T16`。T01~T03 已完成并落盘，T04、T05、T06 亦已完成；T07/T08 代码完成、仅余环境判据（B1~B4 与 GATE-04，见 `docs/STATE.md` §3），T12 与 T14 可与 T09~T11 并行。

### 10.2 已裁决项、阻塞项与回写责任

| 编号 | 状态 | 结论 | 实施落点与责任 |
| --- | --- | --- | --- |
| D2 | **已裁决，文档已回写** | MSRV 修订至 1.99 | `docs/ARCHITECTURE.md` §15.2/§15.3、`.github/CONTRIBUTING.md`、本文 §6.1 已改；**已落地**：`rust-toolchain.toml` `channel = "1.99"` + `Cargo.toml` `rust-version = "1.99"`（T01，`docs/TASKS.md:55`） |
| D3 | **已裁决，降级路径已书面化** | 工具缺失先尝试安装，失败按 `docs/QA-PLAN.md` §3.2 降级并回写，不得静默跳过 | **已执行（T02）**：四工具装齐，GATE-04 按降级顺序 ③ 书面回写（`docs/TASKS.md:56`、`docs/STATE.md` §3 第 2 条） |
| D4 | **已裁决，文档已回写** | 立即发布 Apache-2.0 | **已落地（T03）**：根 `LICENSE` Apache-2.0 全文 + 根与三 crate `license = "Apache-2.0"`，`README.md` 许可节已同步（`docs/TASKS.md:57`） |
| D5 / Q-11 | **已裁决（方案 A）** | 安装版 `requireAdministrator`；asInvoker 形态只做只读降级 | 架构/QA/UI/CLI 文档已全部改写；**工程师**按 §8.4 实现（T07 双 manifest、T13 权限框架） |
| D6 | **已裁决** | 便携零例外，废除 `/internal:apply-op` | 架构/CLI/QA/UI/API 文档已改写；**工程师**不实现任何便携提权写路径（T13，QA 由 TC-SAFE-011 验证） |
| D7 | **已裁决** | `partial_path` 以 `CleanupItem{selected:false}` 进清单；超时默认「暂停等待用户选择」 | 架构/DATA-MODEL/QA 已改写；**落位（架构师裁定，2026-12-31）**：`partial_path → risk >= caution` 与默认 `selected:false` 的构造在 **T09/T10** 的扫描/记录解析阶段写入（不在 T08 core 规则基座补字段），对应 TC 已由 QA 在 `docs/QA-PLAN.md` §6.5 登记为 `TC-LEFTOVER-013`；超时默认动作在 M2 的卸载向导实现（T18 细化） |
| D8 / Q-06、Q-08 | **已裁决** | QA 门禁按 Q-04/06/07/08；M1~M5 未签名内部构建 + sha256；`VERSION` 唯一来源、build 号只注入不回写 | **工程师**在 `build.rs` 与 CI 落地（T07）；QA 按 Q-06 断言（B1） |
| D11 | **已知坑（外部未验证）** | ENV-01~16 的快照 VM 与 Win7 实机当前不可用 | **QA**在门禁报告标注未验证格并记入 `docs/STATE.md`；不阻断 M1 的 L1~L2 门禁 |
| D12 | **已裁决** | M1 不含 `installer/installer.iss` | 归入 M5 的 T21；M1 只交付可执行产物与构建校验值 |
| 环境阻塞 | **部分解除（Windows SDK 待主理人推进）** | 已解除：1.99 工具链与 `i686-pc-windows-msvc` 目标已装、四件门禁工具可用；仍存在：缺 Windows SDK（`kernel32.lib`/`rc.exe`）致 B1~B4 链接、`cargo test --workspace` 与 GATE-04 不可执行 | **待主理人推进**：安装 Windows SDK 或提供带 SDK 的 runner 后复跑 §6.5 就绪判据与 §9.2 构建矩阵；已回写 `docs/STATE.md` §3 |
| 归档裁定（本轮） | **已裁定（架构师，2026-12-31）** | `norm()` 不做完整 NFKC、SBOM 归档 `/reports/sbom/<crate>.cdx.json`、本轮不升版（T16 通过时统一升 `0.2.0`） | 已回写 `docs/ARCHITECTURE.md` §15.1/§15.4、`docs/QA-PLAN.md` §3.2、本文 §6.2/§6.3/§8.2、`docs/STATE.md` 与 `CHANGELOG.md` `[Unreleased]` |

> 回写责任：需求结论以 `docs/PRD.md` 为准（唯一来源），架构约束以 `docs/ARCHITECTURE.md` 为准，门禁判定以 `docs/QA-PLAN.md` 为准；本轮（架构师）已完成 `docs/ARCHITECTURE.md`、`docs/API-REFERENCE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/CLI-REFERENCE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md`、`docs/TASKS.md`、`docs/STATE.md`、`README.md`、`.github/CONTRIBUTING.md`、`CHANGELOG.md` 与本文件 §6~§10 的同步。
