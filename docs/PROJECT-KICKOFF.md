# 项目启动规格书

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/PROJECT-KICKOFF.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（启动规格） |
| 责任人 | 齐活林（交付总监，汇编）；许清楚（产品）、高见远（架构）、严过关（QA）分章产出 |
| 关联文档 | `docs/PRD.md`、`docs/ROADMAP.md`、`docs/RISKS.md`、`docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/QA-PLAN.md`、`docs/USER-GUIDE.md`、`docs/FAQ.md`、`docs/CLI-REFERENCE.md`、`docs/API-REFERENCE.md`、`docs/EXAMPLES.md`、`README.md`、`CHANGELOG.md`、`.github/CONTRIBUTING.md`、`docs/TASKS.md`、`docs/STATE.md`、`PROMPT.md` |

> **状态声明**：仓库处于 `0.1.0`（M0 文档基线 + M1 工程落码）。文档体系已全部交付（`docs/` 16 份）；Rust 三 crate 工作区、`crates/uninstaller-core` 规则基座与扫描模块、platform 三视图数据源/图标/能力探测已落盘（T01~T03 完成，T07/T08/T09/T10 代码完成，构建、覆盖率、L2 契约测试与 SQLite 判据受本机环境阻塞），M1 的 UI 与搜索（T11~T16）未实现，**尚无可运行的产品形态**（`README.md:10`、`README.md:152`、`CHANGELOG.md:68`、`docs/STATE.md` §1）。本规格书定义「启动开发」的目标、范围、约束、节奏与交付标准，并如实列出 M1 开工前的阻塞项；文中除已落码的工程骨架、core 基座、platform 数据源与扫描去重模块外，能力均处于需求与设计阶段。

## 目录

- [0. 结论先行](#0-结论先行)
- [1. 项目目标与核心功能范围](#1-项目目标与核心功能范围)
- [2. 目标用户与使用场景](#2-目标用户与使用场景)
- [3. 关键需求与验收标准](#3-关键需求与验收标准)
- [4. 交付物及其优先级](#4-交付物及其优先级)
- [5. 技术约束与限制条件](#5-技术约束与限制条件)
- [6. 项目阶段划分、里程碑与时间预期](#6-项目阶段划分里程碑与时间预期)
- [7. 探索性任务、风险点与待裁决项](#7-探索性任务风险点与待裁决项)
- [8. 输出要求：成果、结构与可交付完成度](#8-输出要求成果结构与可交付完成度)
- [9. 权威口径与阅读路径](#9-权威口径与阅读路径)

---

## 0. 结论先行

| 维度 | 结论 |
| --- | --- |
| 项目定位 | Windows-only 专业卸载与系统清理工具，纯 Rust 原生 egui/eframe 单二进制，clean-room 参考 CrystalIDEA Uninstall Tool v3.8.2 的公开功能分类与交互模式（`docs/PRD.md:48-52`、`README.md:8`） |
| 需求基线 | FR-01~FR-14、NFR-01~NFR-08、56 条 AC 编号自洽，M0~M6 追踪矩阵完整（`docs/PRD.md:105-120`、`docs/QA-PLAN.md:688-747`） |
| 开工判定 | **M1 已开工并完成首批落码**：用户已裁决 D2（MSRV 1.99）、D3（门禁工具先装、失败则书面降级）、D4（Apache-2.0）、D5（Q-11 方案 A）、D6（便携零例外）、D7（`partial_path` 与超时默认动作）、D8（Q-04/06/07/08）、D12（M1 不含 `installer.iss`）；架构解阻 T06 与门禁编号对齐 T04 已闭环，T01（1.99 工具链 + `i686-pc-windows-msvc`）、T02（四件门禁工具装齐）、T03（`LICENSE` Apache-2.0）已完成，T07/T08/T09/T10 的代码已落盘（`docs/TASKS.md:55-57,76-79`）。**当前唯一阻塞是环境**：`cl.exe` 不在 PATH 且缺 UCRT/Windows SDK 头文件（`C1034: stdio.h: 不包括路径集`、`kernel32.lib`/`rc.exe` 缺失），GNU 侧 `dlltool` 无配套 `as.exe`（无法生成 import library），B1~B4 链接、`cargo test --workspace`、platform L2 契约测试、`apps_cache` SQLite 端与 GATE-04 覆盖率不可执行（`docs/STATE.md` §3）；B-03/B-04/B-06/B-09 剩余的是 DDL 迁移与扫描实测（T10 代码就位、运行待测）与 `installer.iss`（D12：随 M5 的 T21）（`docs/IMPLEMENTATION-SPEC.md` §6.5、§9.3） |
| 首阶段目标 | M1 / v0.2.0：四类分组应用列表、扫描去重、搜索排序、详情跳转、UAC 权限框架与简中文案基线（`docs/ROADMAP.md:123-133`） |
| 周期估算 | FR 文档 Effort 合计 19.5 人月；含配套投入约 22~23 人月，**2 名全时工程师约 49~55 周（11~13 个月）**，另加 M1 前 P0 解阻 1~2 周；均为规划估算假设、非承诺日期（见 §6） |
| 交付标准 | 本规格书交付＝8 章齐备且证据可核；工程交付分「M1 可交付」与「M6 GA 可交付」两档（见 §8.3） |

---

## 1. 项目目标与核心功能范围

### 1.1 一句话定位

Windows 桌面端专业卸载与系统清理工具，采用**纯 Rust 原生 egui/eframe** 实现（无 WebView、无前端运行时），单二进制为核心，提供安装版与便携版两种分发形态（`docs/PRD.md:48-50`、`README.md:8`、`README.md:132`）。参考 CrystalIDEA Uninstall Tool v3.8.2 的公开交互模式与功能分类，clean-room 独立实现（`docs/PRD.md:52-61`、`docs/PRD.md:653`）。

### 1.2 业务目标与可衡量成功指标

PRD 定义 3 个正交目标（`docs/PRD.md:42-46`），指标取自 NFR 与 QA 门禁，不另造口径：

| 目标 | 内容（`docs/PRD.md`） | 可衡量成功指标（含证据） |
| --- | --- | --- |
| 全面可见 | 以统一列表覆盖桌面应用、系统更新与组件、隐藏项、Microsoft Store Apps 四类来源，提供准确安装信息、大小估算与来源追溯（`docs/PRD.md:44`） | 四类分组计数之和 = 去重后条目总数；同一应用存在于 HKLM 64 位与 `Wow6432Node` 时仅 1 行、来源标签数 = 实际来源键数（AC-01-2，`docs/PRD.md:148`）；`apps_cache` 命中冷启动至首屏 ≤2s、万级条目阶段 A 扫描 ≤3s（缓存预热后 P95，NFR-01，`docs/PRD.md:413-415`） |
| 彻底清理 | 「内置卸载器 → 残留深度扫描（启发式 + 安装追踪）→ 复核勾选 → 强制删除兜底」分层机制；**覆盖度以追踪数据与启发式规则命中为界，不承诺 100% 检出**（`docs/PRD.md:45`） | 默认勾选集合严格等于 `safe && !locked`；取消勾选项 100% 不进入删除队列且日志可查（AC-04-1、AC-05-2，`docs/PRD.md:204`、`docs/PRD.md:226`、`docs/QA-PLAN.md:451`）；受保护项被删数 = 0（QG-04，`docs/QA-PLAN.md:51`） |
| 安全可控 | 风险分级、白名单、默认最小勾选、二次确认、操作日志与权限最小化，保证动作可预期、可复核、可追溯（`docs/PRD.md:46`） | 静默失败数 = 0、**asInvoker 形态**下只读能力 100% 可用（D5）、写操作 100% 拦截有提示（QG-03，`docs/QA-PLAN.md:50`）；权限错误统一映射「操作+对象+错误码+建议」（AC-13-3，`docs/PRD.md:382`）；导出 HTML 无卸载命令明文、日志逐次尝试与错误码可查（AC-08-1/3，`docs/PRD.md:284`、`docs/PRD.md:286`） |

### 1.3 In Scope：FR-01~FR-14 按优先级与里程碑分组

优先级定义：P0 = Must have（GA 门槛）、P1 = Should have、P2 = Could have、P3 = Won't have in v1.0（`docs/PRD.md:103`、`docs/ROADMAP.md:26-31`）。

| 优先级 / MoSCoW | 编号与功能 | 目标里程碑 | 一句话说明（依据 `docs/PRD.md:105-120`） |
| --- | --- | --- | --- |
| **P0 / Must** | FR-01 应用列表与扫描 | M1 / v0.2.0 | 四类分组统一呈现注册表、Windows Installer、Appx/MSIX 与隐藏项（`docs/PRD.md:107`） |
| **P0 / Must** | FR-02 搜索与筛选 | M1 / v0.2.0 | 即时模糊匹配、Esc 清空、按名称/大小/日期排序并记忆（`docs/PRD.md:108`） |
| **P0 / Must** | FR-03 软件信息查看 | M1 / v0.2.0 | 详情面板与注册表/目录/官网/搜索四项跳转（`docs/PRD.md:109`） |
| **P0 / Must** | FR-13 权限与 UAC 处理 | M1 / v0.2.0 | 安装模式 `requireAdministrator`、便携模式 `asInvoker`；asInvoker 形态只读降级（用户裁决 D5 = 方案 A，见 §7.5 Q-11；`docs/PRD.md:119`） |
| **P0 / Must** | FR-04 卸载向导 | M2 / v0.3.0 | 自带卸载器调用、超时与进程终止、残留复核勾选（`docs/PRD.md:110`） |
| **P0 / Must** | FR-05 残留文件与注册表清理 | M2 / v0.3.0 | 启发式 + 追踪数据、风险分级、占用检测与重启延迟删除（`docs/PRD.md:111`） |
| P1 / Should | FR-06 强制卸载 | M3 / v0.4.0 | 跳过卸载器，清理服务/驱动/COM/关联/快捷方式并 unpin（`docs/PRD.md:112`） |
| P1 / Should | FR-07 批量卸载与批量强制删除 | M3 / v0.4.0 | 多选、合并残留清单供复核、仅删除列表项（`docs/PRD.md:113`） |
| P1 / Should | FR-08 导出与日志 | M3 / v0.4.0 | HTML 列表报告、XML 残留清单、详细操作日志与保存（`docs/PRD.md:114`） |
| P1 / Should | FR-11 启动项管理 | M4 / v0.5.0 | Run 键/启动文件夹/任务计划/UWP，启停增删与来源跳转（`docs/PRD.md:117`） |
| P1 / Should | FR-09 多语言与主题 | M5 / v0.6.0 | 简中→繁中→英回退链、语言持久化与明/暗/跟随系统（`docs/PRD.md:115`） |
| P2 / Could | FR-10 安装追踪器 | M4 / v0.5.0 | ETW 实时追踪优先，可选内核 minifilter（P3 条件），嵌套合并与追加（`docs/PRD.md:116`、`docs/PRD.md:122`） |
| P2 / Could | FR-12 便携模式与配置隔离 | M5 / v0.6.0 | U 盘运行、不写系统注册表、配置随程序目录（`docs/PRD.md:118`） |
| P2 / Could | FR-14 命令行与系统工具集成 | M5 整体验收（M4 部分） | `/install`、`/install_log`、`/uninstall_service` 随 FR-10 在 M4 先行交付；`/startup`、`/store_apps` 在 M5 交付（`docs/PRD.md:391`、`docs/ROADMAP.md:159`） |

范围补充：简中文案基线随 M1 落地，多语言切换与主题切换在 M5（`docs/PRD.md:122`）；Win7/8/8.1/10/11（x86/x64，Win11 ARM64 通过 x64 模拟运行）在 NFR-02 矩阵内（`docs/PRD.md:428-441`）。

### 1.4 Out of Scope：明确非目标

| 非目标 | 口径与证据 |
| --- | --- |
| 自动更新 | 无自动检查/下载/安装更新通道；升级方式为覆盖安装（安装版）或替换可执行文件并保留 `data\`（便携版）；构建脚本禁止网络访问、无运行时下载（`docs/FAQ.md:445-447`、`docs/USER-GUIDE.md:126-130,549`、`docs/ARCHITECTURE.md:1519`） |
| 静默无人值守卸载 | 明确排除「无人值守静默自动卸载」（`docs/PRD.md:67`）；所有删除动作须经复核勾选与分级二次确认（`docs/PRD.md:454`） |
| macOS / Linux（及 Win XP/Vista） | 明确不支持；仅预留平台抽象接口，本版本不交付非 Windows 实现（`docs/PRD.md:67`、`docs/PRD.md:437-440`、`docs/FAQ.md:293,299`） |
| 运行期降权 | 安装版与便携版为两条构建配置，**不做运行期降权**（`docs/PRD.md:377`、`docs/PRD.md:612`、`docs/ARCHITECTURE.md:572`）；Q-11 裁决不得突破此边界 |
| 第三方软件安装与升级 | 明确排除「第三方软件安装与升级」（`docs/PRD.md:67`）；「Install & Trace」仅启动安装程序并追踪其文件/注册表改动（`docs/PRD.md:312-315`） |
| 其余 PRD 明示非目标 | 通用磁盘清理、注册表整体优化、杀毒/反恶意软件、系统还原点替代、云端账号与遥测；替换 Windows「添加/删除程序」列为 P3、不作为 GA 门槛（`docs/PRD.md:67,392`） |
| P3 条件性能力（不纳入 v1.0 门槛） | 内核 minifilter 驱动正式发布、原生 ARM64 编译、超过 3 种语言全量翻译、非 Windows 平台抽象实现（`docs/ROADMAP.md:208`、`docs/PRD.md:316,439`） |

---

## 2. 目标用户与使用场景

### 2.1 Persona 表

角色、痛点与主要依赖功能取自 `docs/PRD.md:75-80`；「核心诉求」归纳自同表与用户故事（`docs/PRD.md:92-97`）；「使用频率」为基于场景描述的定性标注，非文档硬指标。

| 角色 | 特征 | 核心痛点 | 核心诉求 | 使用频率（定性） | 主要依赖功能（`docs/PRD.md:77-80`） |
| --- | --- | --- | --- | --- | --- |
| 个人用户 | 日常装机与软件更替，1~3 台 PC | 卸载后残留占空间、弹窗与开始菜单混乱、找不到 Store 应用入口 | 快速确认目标、干净卸载并复核残留，避免误删 | 低频~中频（装机与软件更替时） | FR-01、FR-02、FR-04、FR-05 |
| IT 管理员 | 负责部门终端软件标准化与故障排查 | 需要批量清理、命令行与可审计日志、启动项溯源 | 批量合并复核、脚本化调用、导出留档 | 中频（终端标准化/故障排查时） | FR-07、FR-08、FR-11、FR-14 |
| 极客/高级用户 | 熟悉注册表、服务、COM、进程与驱动 | 需要跳过损坏卸载器、精确勾选残留、查看来源键与跳转 regedit | 强制删除兜底、来源可追溯、细粒度控制 | 按需（遇到顽固/损坏软件时） | FR-03、FR-05、FR-06、FR-10 |
| 企业运维 | 镜像制作、重装前清理、U 盘现场维护 | 不能污染系统注册表、需要便携模式与跨机器一致体验 | 便携零系统痕迹、换盘符偏好保留、日志导出到 U 盘 | 现场按需（镜像/重装/维护时） | FR-12、FR-13、FR-08、FR-14 |

### 2.2 端到端使用场景（A~F）

| 场景 | 前置 | 触发 | 关键步骤 | 预期结果 | 关联 FR / AC（证据） |
| --- | --- | --- | --- | --- | --- |
| **A 常规卸载** | 标准安装版已提权；四类分组列表已扫描完成；目标非 `forced_only` | 选中目标按 Enter / 右键「卸载」（`docs/PRD.md:84`、`docs/USER-GUIDE.md:328`） | ① 确认目标 → ② 检测运行进程（名称/PID）→ ③ 调用自带卸载器并受 600s 超时控制 → ④ 深度残留扫描（追踪优先 + 启发式）→ ⑤ `wizard-review-tree` 复核（默认只勾 `safe`）→ ⑥ `.reg` 备份 + 执行删除 → ⑦ 结果摘要与日志（`docs/PRD.md:196-202`、`docs/USER-GUIDE.md:328-335`） | 取消勾选项 100% 不进入删除队列并记 `skipped-by-user`；注册表删除前备份；占用项按类型分流至原生重启删除/自有队列 | FR-04、FR-05；AC-04-1~4、AC-05-1~5（`docs/PRD.md:204-208`、`docs/PRD.md:224-230`） |
| **B 损坏卸载器 / 强制卸载** | 卸载器缺失、报错、挂起，或命中 `rule.forced-only.microsoft-edge`（发布者 `Microsoft Corporation` 且名称匹配 `Microsoft Edge*`，含 WebView2 Runtime） | Shift+Del / 右键「强制删除」；或向导超时后选「转为强制删除」（`docs/PRD.md:85`、`docs/PRD.md:201`、`docs/USER-GUIDE.md:358`） | 二次确认「将跳过软件自带卸载程序，直接删除所选内容」→ 进入全量分类复核（`Services & Drivers`、`COM & Shell Extensions`、`File Associations`、`Shortcuts`、`Scheduled Tasks` + 文件/注册表残留）→ unpin 先于文件删除 → 按风险分级确认（`docs/PRD.md:238-241`、`docs/USER-GUIDE.md:359-361`） | 不执行任何 `UninstallString`；unpin 成功/失败均写日志（失败记 Warn 不阻断）；`critical` 默认不勾选且二次确认；Win10+ 任务栏固定区注册表不被改写 | FR-06、FR-04 规则 6；AC-06-1~4（`docs/PRD.md:244-249`、`docs/FAQ.md:177-184`） |
| **C 安装后精准清理（Install & Trace）** | 标准安装模式、管理员会话、ETW 可用（Win8+ 现代会话；Win7 退化为 `NT Kernel Logger` 独占会话且未被占用） | 资源管理器右键「Install & Trace」/ 主窗口 / 托盘 / `/install [setupfile]`（`docs/PRD.md:312-317`） | 建立 ETW 会话 → 运行安装程序并监听进程树（PID + 创建时间）→ 记录文件/注册表/重命名事件 → 嵌套安装合并与追加 → 关联条目标记 `Traced` → 卸载时复核清单以追踪残留为主体并与启发式合并去重（`docs/PRD.md:315-319`、`docs/PRD.md:200`） | 列表显示 `Traced`；追踪残留可在复核窗口展示；ETW 不可用或会话被占用时明示原因不崩溃；`partial_path` 仅展示、不入默认勾选 | FR-10、FR-04、FR-05；AC-10-1~3、AC-05-1（`docs/PRD.md:321-326`、`docs/FAQ.md:217-225`） |
| **D 启动项治理** | Win8+（状态与任务管理器同源 `StartupApproved`）；Win7 按「本工具托管」口径（`docs/PRD.md:337`） | 开机变慢，按 Ctrl+Tab 切到 Startup 视图（`docs/PRD.md:87`、`docs/PRD.md:558`） | 按来源/命令行筛选定位 → 禁用（Win8+ 写 `StartupApproved` 首字节 `0x02`/`0x03`；Win7 移入 `HKCU\Software\rust-uninstaller\DisabledStartup`）或删除（二次确认）→ F5 刷新 → Ctrl+S 导出 HTML（`docs/PRD.md:335-339`） | Win8+ 与任务管理器「启动」页状态一致；Win7 界面标注「此系统版本无系统级启停，禁用由本工具托管」；UWP 无法完整枚举时显示「UWP 启动项可能不完整」而非空白；HTML 报告无卸载命令明文 | FR-11、FR-08；AC-11-1~5、AC-08-1（`docs/PRD.md:341-347`、`docs/PRD.md:284`） |
| **E 现场维护（便携版）** | U 盘便携包（含可执行文件、`portable.flag`、`README.txt`、可写 `data\`）；`asInvoker` 最小权限（`docs/USER-GUIDE.md:142-145`） | 运维人员从 U 盘运行便携版（`docs/PRD.md:88`） | 相对路径读取配置与缓存 → 用户级浏览/搜索/清理/启动项管理 → 导出日志到 U 盘；不触发追踪服务、右键扩展与 `PendingDeleteCleanup` 计划任务（`docs/PRD.md:355-357`、`docs/USER-GUIDE.md:145-147`） | 运行前后系统注册表新增项与服务列表差异为空；换盘符后语言、主题、排序偏好与排除列表完整保留；只读介质降级为只读运行不崩溃；需服务入口禁用并给原因 | FR-12、FR-13、FR-08；AC-12-1~4（`docs/PRD.md:360-365`、`docs/FAQ.md:229-238`） |
| **F 拒绝 UAC / 只读降级** | 启动触发 UAC 的权限场景（用户裁决 D5：仅 asInvoker 形态适用；标准安装版拒绝 UAC 时 Windows 不创建进程，见 §7.5 Q-11） | 用户拒绝 UAC 或以非管理员组登录（`docs/PRD.md:375`、`docs/FAQ.md:84`） | `permission-banner` 常驻 → 写操作全部禁用并附原因 → 浏览、搜索、排序、详情跳转（注册表跳转除外）与 HTML 导出 → 可点击「以管理员身份重新启动」，再次拒绝不弹模态、不循环提权（`docs/USER-GUIDE.md:123-124`、`docs/FAQ.md:88-89`） | 只读能力全部可用，写操作 100% 拦截有提示，零静默失败，日志含错误码；程序不崩溃 | FR-13、NFR-03；AC-13-2、AC-13-3、QG-03（`docs/PRD.md:379-383`、`docs/QA-PLAN.md:50,600,623`） |

---

## 3. 关键需求与验收标准

### 3.1 可验收性总判定

**当前所有 AC 均不可直接验收**：工作树共 122 个文件（`docs/` 16 份、全仓库 Markdown 20 份；文档侧 23 + 工程侧 99，`git ls-files --cached --others --exclude-standard` 实测 122 个已跟踪），已有 Rust 工作区、core 规则基座与扫描模块、platform 数据源与能力探测（T07/T08/T09/T10 代码完成）但**无可执行产物**（B1~B4 受 Windows SDK 缺失阻塞）（`README.md:10`、`README.md:152`、`docs/STATE.md` §3），且 §7.2 中仍需工程落地的项（B-03、B-04/B-06 的迁移与实测、B-09）未完成（架构侧裁定已由 T06、门禁口径已由 T04 闭环）。下表「可直接验收」列全部为「否」，并标出文档级/工程级前置。

### 3.2 M1 关键 P0 需求与 AC

| 需求（优先级 / 里程碑） | 需求摘要 | 对应 AC ID | 可量化验收判据（`docs/PRD.md`） | 可直接验收 | 阻塞原因 |
| --- | --- | --- | --- | --- | --- |
| FR-01 应用列表与扫描（P0 / M1，`docs/PRD.md:128-151`） | 四类固定分组；数据源含 HKLM/HKCU 32/64 位视图（含 Wow6432Node）、Windows Installer、Appx/MSIX、隐藏标记；去重键 `(规范化名称, 发布者, 锚点)`，来源键为多值属性不参与去重；阶段 A/B 两阶段 | AC-01-1 | `apps_cache` 命中冷启动至首屏 ≤2s；首次无缓存 ≤8s（放宽项，仅记基准）；万级条目阶段 A 扫描 ≤3s（缓存预热后 P95）；阶段 B 异步不阻塞首屏与交互（`docs/PRD.md:147`、`docs/PRD.md:413-424`） | 否 | 三 crate 工作区、core 规则基座与扫描模块（T10 阶段 A/B、四类分组、去重合并、大小估算）、platform 三视图数据源/图标/能力探测（T09）已落码，**构建链接受缺 Windows SDK 与 GNU `dlltool` 无配套 `as.exe` 阻塞**；`apps_cache` 的 `source_fingerprint` 列与 SQLite 端代码已按 B-04 落位、迁移与冷启动实测归 T10（代码就位、运行待测）（`docs/ARCHITECTURE.md:963`、`docs/QA-PLAN.md:686`）；性能基准机与数据集未建立 |
| 同上 | 同上 | AC-01-2 | 四类分组计数之和 = 去重后条目总数；同应用同时存在于 HKLM 64 位与 `Wow6432Node` 时仅 1 行、来源标签数 = 实际来源键数（固定测试用例，`docs/PRD.md:148`） | 否 | 扫描与去重编排未开始（T10）；去重键的 core 实现与单测已落码（T08，`crates/uninstaller-core/src/search/dedup.rs`），来源键多值属性统计待 T09/T10 接线 |
| 同上 | 同上 | AC-01-3 | F5 刷新后新增/删除条目准确反映系统状态；增量刷新不引起列表闪烁（`docs/PRD.md:149`） | 否 | 无实现；「不引起列表闪烁」不可量化（见 §3.4） |
| 同上 | 同上 | AC-01-4 | 损坏键与不可读路径仅产生日志与降级标记，扫描完成率 100%（不中途退出）（`docs/PRD.md:150`） | 否 | 无实现与崩溃隔离测试 |
| FR-02 搜索与筛选（P0 / M1，`docs/PRD.md:153-169`） | 即时模糊匹配名称/发布者/安装路径，支持子序列；Esc 清空；名称/大小/日期排序与列宽持久化；按分组/`Traced`/最近安装筛选；超 256 字符截断 | AC-02-1 | 输入变更后 ≤100ms 呈现过滤结果（万级条目，`docs/PRD.md:165`、`docs/PRD.md:416`） | 否 | 无实现与万级数据集 |
| 同上 | 同上 | AC-02-2 | Esc 一次清空搜索框且列表恢复（`docs/PRD.md:166`） | 否 | 无实现 |
| 同上 | 同上 | AC-02-3 | 修改排序或列宽后重启应用，设置保持一致（`docs/PRD.md:167`） | 否 | 配置存储模块与 `AppConfig.sorting`/`columns` 无实现（`docs/USER-GUIDE.md:184-185`） |
| 同上 | 同上 | AC-02-4 | 模糊匹配对空格、大小写与常见缩写容忍，不误命中其他分组（`docs/PRD.md:168`） | 否 | 无实现；「常见缩写」集合未枚举（见 §3.4） |
| FR-03 软件信息查看（P0 / M1，`docs/PRD.md:171-188`） | 详情展示版本/发布者/路径/日期/大小/官网/分组/来源键/Traced/卸载命令脱敏预览；Ctrl+R/E/W/G 四项跳转，Ctrl+R 失败自动降级复制来源键；非 `http/https` 拦截 | AC-03-1 | 四个快捷键在列表焦点下各自触发对应动作并给成功/失败反馈；Ctrl+R 失败自动降级为复制来源键并提示、不弹错误对话框（`docs/PRD.md:185`） | 否 | 无实现 |
| 同上 | 同上 | AC-03-2 | 非法或缺失 URL 不导致浏览器打开异常或程序崩溃（`docs/PRD.md:186`） | 否 | 无实现 |
| 同上 | 同上 | AC-03-3 | 详情字段与数据源读取值一致，估算大小有明确标记（`docs/PRD.md:187`） | 否 | 无实现；字段集与估算口径需固化（见 §3.4） |
| FR-13 权限与 UAC（P0 / M1，`docs/PRD.md:367-383`） | 安装模式提权、便携模式 `asInvoker`；**asInvoker 形态**只读浏览/搜索/详情/HTML 导出（D5）；权限错误映射「操作+对象+错误码+建议」；不做运行期降权 | AC-13-1 | 标准安装模式启动即请求管理员权限（`docs/PRD.md:380`） | 否 | 两份清单已落盘（`resources/app.manifest` `requireAdministrator`、`resources/app.portable.manifest` `asInvoker`，T07），口径已按 D5 方案 A 定稿；断言需 B1 构建与 UAC 实测（T13/T16，`docs/ARCHITECTURE.md:568`、`docs/QA-PLAN.md:163`） |
| 同上 | 同上 | AC-13-2 | **asInvoker 形态**下只读功能全部可用，写操作有明确拦截提示（`docs/PRD.md:381`） | 否 | Q-11 已裁决为方案 A：标准安装版 `requireAdministrator` 被拒绝时 Windows 不创建进程，「拒绝 UAC 后只读」只适用 asInvoker 形态；只读清单与写操作拦截清单已回写 `docs/PRD.md`、`docs/USER-GUIDE.md`（T05） |
| 同上 | 同上 | AC-13-3 | 权限不足场景下无任何静默失败，日志含错误码（`docs/PRD.md:382`） | 否 | 错误映射模块与日志无实现 |

M1 同时覆盖 NFR-01 性能（`docs/PRD.md:409-426`）、NFR-02 兼容性（`docs/PRD.md:428-441`）、NFR-03 权限（`docs/PRD.md:443-448`）、NFR-04 只读部分（`docs/PRD.md:450-457`）、NFR-05/06/07/08（`docs/ROADMAP.md:126`）。M1 准出另要求 Win7/8.1/10/11 冒烟通过并登记降级项（Win7 覆盖 SP1 实机与 RDP 会话，`docs/ROADMAP.md:133`、`docs/RISKS.md:220`）。

### 3.3 M2 关键 P0 需求与 AC

| 需求（优先级 / 里程碑） | 需求摘要 | 对应 AC ID | 可量化验收判据（`docs/PRD.md`） | 可直接验收 | 阻塞原因 |
| --- | --- | --- | --- | --- | --- |
| FR-04 卸载向导（P0 / M2，`docs/PRD.md:190-208`） | 流程：确认目标→进程检测→自带卸载器→等待与超时→深度残留扫描→复核窗口→执行删除→结果摘要；默认超时 600s（60~3600 可配）；超时三选项；复核窗口分 `File System (N items)` / `Registry (N items)`；Edge 固化规则 `rule.forced-only.microsoft-edge` | AC-04-1 | 复核窗口准确显示两组条目数，取消勾选后相应项不进入删除队列且日志可查（`docs/PRD.md:204`） | 否 | FR-01/02/03/13 未实现；无向导编排与删除队列 |
| 同上 | 同上 | AC-04-2 | 超时配置生效，超时提示出现且「继续等待 / 终止卸载器 / 转为强制删除」三个选项均可用（`docs/PRD.md:205`、`docs/PRD.md:197`） | 否 | 无超时状态机；默认动作已裁决（D7：不自动执行破坏性动作、未响应时暂停等待、破坏性按钮不默认聚焦，§7.5）；QA 用例 TC-UNINSTALL-002 规定 60s 测试配置（`docs/QA-PLAN.md:438`） |
| 同上 | 同上 | AC-04-3 | 完整流程的每一次卸载器调用与结果均写入日志（`docs/PRD.md:206`） | 否 | 无日志模块与卸载执行器 |
| 同上 | 同上 | AC-04-4 | 流程任意阶段取消后程序保持可用，已完成动作有明确摘要（`docs/PRD.md:207`） | 否 | 无实现；「任意阶段」「保持可用」需枚举量化（§3.4） |
| FR-05 残留文件与注册表清理（P0 / M2，`docs/PRD.md:210-230`） | 优先级 `traced` > `heuristic` 并合并去重；三级风险 `safe`/`caution`/`critical`，默认仅勾 `safe`；白名单/排除列表命中 `locked`；占用检测与按类型分流延迟删除（文件→`MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`，目录→`pending_deletes` + `\rust-uninstaller\PendingDeleteCleanup`）；注册表删除前 `.reg` 备份；可选隔离区默认关闭 | AC-05-1 | 每个残留项含绝对路径或注册表键、来源（`traced`/`heuristic`）、风险等级与勾选状态（`docs/PRD.md:225`） | 否 | 无残留扫描引擎；M2 需预留 `source=traced` 字段（`docs/ROADMAP.md:109`） |
| 同上 | 同上 | AC-05-2 | 默认勾选集合严格等于 `safe && !locked` 集合；勾选 `caution`/`critical` 触发二次确认（`docs/PRD.md:226`、`docs/QA-PLAN.md:451`） | 否 | **口径已闭环（T05/T06）**：默认勾选统一为 `safe && !locked`（受保护发布者与用户排除经 `locked` 置位，`docs/DATA-MODEL.md` §3.4）；core 侧 `PolicyGateway`/`classify` 已落码（T08），残留扫描与执行未开始（M2/T18） |
| 同上 | 同上 | AC-05-3 | 白名单命中项不进入默认勾选集合且不可静默删除（`docs/PRD.md:227`） | 否 | 策略网关与白名单无实现（`docs/QA-PLAN.md:616`） |
| 同上 | 同上 | AC-05-4 | 占用项按类型分流可查：文件进入原生重启删除登记、目录进入 `pending_deletes`（按 `depth` 深路径优先）；重启兜底后每项写回回执（`state`=done/failed、`attempts`、`last_error`），GUI 下次启动在 `pending-delete-panel` 展示；日志含每次尝试错误码（`docs/PRD.md:228`） | 否 | 延迟删除队列、兜底任务与回执实现未开始（M2/T18）；计划任务注册方未定（E-09）；DDL 枚举序列化口径归 T08/T10（B-06 部分完成） |
| 同上 | 同上 | AC-05-5 | 启用隔离区后被删除文件先进入 `quarantine\<session>\`，超过 7 天或第 11 份会话时清理并在清理前记 Info 日志；隔离区默认关闭（`docs/PRD.md:229`） | 否 | 无隔离区实现；`cleanup.quarantine_files` 默认 `false`（`docs/USER-GUIDE.md:192`） |

### 3.4 PRD 中不可测 / 口径不一致的 AC 与修正建议

| AC ID | 问题类型 | 原文问题 | 修正建议 |
| --- | --- | --- | --- |
| **AC-05-2** | **口径冲突（最高优先级；已闭环：T05/T06）** | 原写「默认勾选集合严格等于 `safe` 集合」，但 FR-05 规则 4 规定命中白名单/排除列表禁止默认勾选（`docs/PRD.md:219`），QA-PLAN 断言 `safe && !locked`（`docs/QA-PLAN.md:451,614`），DATA-MODEL 为 `safe && !locked && !matched_protected_publisher && !matched_user_exclusion`（`docs/DATA-MODEL.md:814`） | **已回写**为「默认勾选集合严格等于 `safe && !locked` 集合」，并明确受保护发布者与用户排除通过 `locked` 置位（`docs/PRD.md` AC-05-2、`docs/ARCHITECTURE.md` §8.1、`docs/DATA-MODEL.md` §3.4）；`docs/ROADMAP.md:141` 与 QA 断言已复核 |
| AC-01-1 | 阈值性质易误判 | 「首次无缓存 ≤8s」明确为「放宽项，不设硬性失败线，仅记录基准」（`docs/PRD.md:414,423`） | 保持为基准记录项而非通过/失败判据，并在 M1 基准报告固定样本条件（Win10 x64、SSD、1000 条、P95）；补齐 `apps_cache.source_fingerprint` 以固化「缓存命中」条件 |
| AC-01-3 | 不可量化 | 「增量刷新不引起列表闪烁」无闪烁定义与判定方法（`docs/PRD.md:149`） | 量化为「增量刷新期间滚动位置与选中项不变、全表重绘次数 = 0、无空白帧；帧率 ≥30fps、主线程单次阻塞 ≤50ms」（对齐 NFR-01，`docs/PRD.md:417-418`） |
| AC-02-4 | 集合未定义 | 「常见缩写容忍」未枚举缩写集合，无法判定通过与否（`docs/PRD.md:168`） | 固化有限缩写测试集（至少含 PRD 示例 `vscode`→`Visual Studio Code`，`docs/PRD.md:159`），并规定「分组过滤先于匹配、跨分组命中数 = 0」 |
| AC-03-3 | 比对口径模糊 | 「详情字段与数据源读取值一致」未列字段集与估算值误差口径（`docs/PRD.md:187`） | 固定 11 项字段逐项对照（`docs/PRD.md:177`）；估算大小只校验 `≈` 标记与遍历预算 `depth≤8`、`entry≤50000`、单次 ≤2000ms（`docs/USER-GUIDE.md:189,195`） |
| AC-04-2 | 测试参数未在 AC 固化 | 「超时配置生效」未规定测试用超时值与用户不响应时的默认动作（`docs/PRD.md:205`） | 在 AC 中注明 QA 固定测试配置 60s 与倒计时可见性断言（`docs/QA-PLAN.md:438`），并补「超时后默认动作」裁决结论（§7.5） |
| AC-04-4 | 范围不可穷举 | 「任意阶段取消后程序保持可用」未枚举阶段与「可用」判据（`docs/PRD.md:207`） | 按 6 阶段逐阶段取消用例（`docs/USER-GUIDE.md:328`），判据「主进程不退出、无未处理 panic、摘要中已完成动作数与日志条目一致」 |
| AC-13-2 | 功能集合未列举且与权限模型冲突（**已闭环**：D5 + T05） | 「只读功能全部可用」未列举范围；`docs/USER-GUIDE.md:123` 排除「注册表跳转」，且安装版 `requireAdministrator` 被拒时无法启动（`docs/PRD.md:381,373`） | 显式列出只读清单（浏览/搜索/排序/详情与跳转（注册表跳转除外）/HTML 导出）与写操作拦截清单（`docs/QA-PLAN.md:600,623`）（已按 D5 回写） |

> 正面示例：AC-14-1 已改为「0 = 成功、非 0 = 失败」语义，具体取值集合留待 M4 固化回写 `docs/CLI-REFERENCE.md` §1.3（`docs/PRD.md:19,396,399`），属可脚本化验证的表述。

---

## 4. 交付物及其优先级

MoSCoW 与 P0~P3 映射：`P0=Must`（不可裁剪，GA 必须全部达标）、`P1=Should`（GA 应有，资源严重不足时按裁剪策略延期并登记风险）、`P2=Could`（按资源排期）、`P3=Won't have in v1.0`（不纳入 v1.0 验收门槛）（`docs/ROADMAP.md:26-31`）。

### 4.1 交付物基线（M0 文档 23 个文件 + M1 工程落码 99 个文件 = 工作树 122 个文件）

| 类别 | 交付物 | 状态 | 依据 |
| --- | --- | --- | --- |
| 产品与项目文档（4 份） | `docs/PRD.md`、`docs/ROADMAP.md`、`docs/RISKS.md`、`README.md` | 已交付 | `docs/ROADMAP.md:119`、`README.md:43-46` |
| 技术/设计/QA/用户文档（9 份） | `docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/QA-PLAN.md`、`docs/USER-GUIDE.md`、`docs/FAQ.md`、`docs/CLI-REFERENCE.md`、`docs/API-REFERENCE.md`、`docs/EXAMPLES.md` | 已交付（其中 USER-GUIDE/FAQ 为规划稿，CLI/API/EXAMPLES 为设计期参考） | `README.md:47-55` |
| 执行约定（3 份） | `docs/TASKS.md`、`docs/STATE.md`、`PROMPT.md` | 已交付（执行约定） | `README.md` 文档索引（状态列口径）、`git ls-files` |
| 文档根配置与社区指南（5 份） | `.github/CONTRIBUTING.md`、`CHANGELOG.md`、`VERSION`、`.gitignore`、`rust-uninstaller.code-workspace` | 已交付 | `README.md:59-62,181` |
| 本规格书与实施上下文（2 份） | `docs/PROJECT-KICKOFF.md`、`docs/IMPLEMENTATION-SPEC.md` | 已交付（启动规格 + 实施上下文） | `README.md` 文档索引 |
| 工程根配置与许可（6 份） | `Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml`、`.cargo/config.toml`、`deny.toml`、`LICENSE` | M1 首批落码（T01/T03/T07 代码完成） | `docs/TASKS.md:55`、`docs/TASKS.md:57`、`docs/TASKS.md:76`、`docs/ARCHITECTURE.md` §15.1~§15.3 |
| 构建资源与图标（3 份） | `resources/app.manifest`、`resources/app.portable.manifest`、`assets/app.ico` | M1 首批落码（B1~B4 嵌入待 Windows SDK） | `docs/ARCHITECTURE.md` §15.4、`docs/TASKS.md:76` |
| crate 工程与源码（90 份） | 三 crate `Cargo.toml`（`uninstaller-core` / `uninstaller-platform` / `uninstaller-app`）+ `crates/uninstaller-core/src/**` 65 个源文件（7469 行，含 T10 扫描与 D7 落位单测）+ `crates/uninstaller-platform/src/**` 20 个源文件（三视图卸载键/MSI/Store/图标/能力探测/L2 契约测试/`apps_cache` SQLite 端）+ `crates/uninstaller-app/{build.rs,src/main.rs}` | T08/T09/T10 代码完成（覆盖率、platform L2 契约测试与 SQLite 判据受环境受阻）；app 为最小骨架，T11~T16 未开始 | `docs/TASKS.md:76-79`、`docs/STATE.md` §2 |
| **合计** | **122 个文件**（文档侧 23 = 4 + 9 + 3 + 5 + 2；工程侧 99 = 6 + 3 + 90） | 版本展示 `V0.1.0· build 2612301639` 全局一致；本轮不升版（待 T16 通过统一升 `0.2.0`） | `README.md:61`、`README.md:141-145`、`README.md`「仓库结构」（122 文件树） |

> 计数口径以 `git ls-files --cached --others --exclude-standard` 实测为准：工作树 122 个文件 = 已跟踪 122 个（`git ls-files --cached --others --exclude-standard` 实测；文档侧 23 + 工程侧 99）；全仓库 Markdown 20 份（`docs/` 16 份 + `README.md` + `CHANGELOG.md` + `.github/CONTRIBUTING.md` + `PROMPT.md`）。本规格书与执行约定文件均为 M0 基线之后补充落盘；M1 工程落码与受阻项见 `docs/TASKS.md:55-57,76-79` 与 `docs/STATE.md` §2~§3；用户裁决 D2~D8 与 D12 已回写（§7.5），AC-05-2 默认勾选口径已统一为 `safe && !locked`。

### 4.2 工程实现（M1~M6）

| 里程碑 / 版本 | M1 必交 / 本里程碑 Must-Should（含优先级） | 可延后 / 条件触发 | 关键退出条件（证据） |
| --- | --- | --- | --- |
| **M1 / v0.2.0** | **Must（P0）**：FR-01、FR-02、FR-03、FR-13；NFR-01/02/03/04（只读部分）/05/06/07/08；配置存储、i18n 基线、平台抽象接口、egui 应用骨架与 Cargo 工作区骨架（`docs/ROADMAP.md:125-126`、`docs/ROADMAP.md:108-111`） | 多语言切换与主题切换（FR-09 → M5）；相对路径仅预留接口，便携封装 → M5 | 缓存命中冷启动 ≤2s、首次无缓存 ≤8s（仅记基准）、阶段 A ≤3s、搜索 ≤100ms、≥30fps、阻塞 ≤50ms、内存 ≤300MB、图标 LRU ≤64MB；四类分组计数准确；asInvoker 形态下只读可用（D5）；Win7/8.1/10/11 冒烟（`docs/ROADMAP.md:127-133`） |
| M2 / v0.3.0 | **Must（P0）**：FR-04、FR-05；NFR-04、NFR-07（`docs/ROADMAP.md:137-138`） | 合并追踪残留的高置信度能力随 FR-10 在 M4 回写，M2 仅预留 `source=traced` 字段（`docs/ROADMAP.md:109`） | 取消勾选零删除且日志可查；默认勾选严格等于 `safe && !locked`；四类异常（损坏卸载器/超时/权限不足/占用）有提示与日志；延迟删除重启后可复核；系统关键路径零误删（`docs/ROADMAP.md:139-144`、`docs/QA-PLAN.md:451`） |
| M3 / v0.4.0 | **Should（P1）**：FR-06、FR-07、FR-08（`docs/ROADMAP.md:146-149`） | CSV 导出为可选增强、不作为 GA 门槛（`docs/PRD.md:281`） | 强制卸载不调用 `UninstallString`、unpin 先于文件删除；批量合并计数准确；`Batch Remove Entries` 零副作用；HTML 无卸载命令明文、XML 勾选状态一致、日志含错误码（`docs/ROADMAP.md:150-154`） |
| M4 / v0.5.0 | **Should（P1）**：FR-11；**Could（P2）**：FR-10 ETW 基线、FR-14 三参数（`/install`、`/install_log`、`/uninstall_service`）与 `RemoveService.cmd`（`docs/ROADMAP.md:156-159`） | 内核 minifilter 驱动 → P3 条件触发；FR-14 另两参数 → M5 | Win8+ 禁用状态与任务管理器一致、Win7 按 AC-11-1 托管口径；`Traced` 与追踪残留可展示；ETW 不可用给降级提示；`/uninstall_service` 幂等（`docs/ROADMAP.md:160-165`） |
| M5 / v0.6.0 | **Should（P1）**：FR-09；**Could（P2）**：FR-12、FR-14 剩余两参数（`/startup`、`/store_apps`）与系统工具入口；安装版与便携版打包（`docs/ROADMAP.md:167-170`） | 若 ETW 在 Win7/Win8 验证未通过，FR-10 可降级为仅 Win10/11 提供追踪（`docs/ROADMAP.md:209`） | 简中 100%、繁中术语抽检、非法语言回退；便携零系统写入、换盘符偏好保留；五个公开参数脚本化验证、单实例互斥；两条构建配置在 Win7~11 可安装/可运行（`docs/ROADMAP.md:171-175`） |
| M6 / v1.0.0（GA） | 全量 P0/P1/P2 交付项；全量回归、性能与压力测试、权限与误删安全审计、崩溃隔离与日志完善、代码签名与发布产物、依赖许可证清单与 SBOM、`LICENSE`、发布说明（`docs/ROADMAP.md:177-180`） | 第一级裁剪：P3 内核驱动正式发布、原生 ARM64 编译、替换「添加/删除程序」、>3 语言全量翻译、非 Windows 平台抽象实现；第三级：M5 审校资源不足时 FR-09 先交付「简中+英文+繁中回退链」 | P0 与 GA 范围 P1/P2 AC 100% 通过；NFR 达标、无 P0/P1 未关闭缺陷；GA 门槛风险已缓解或有经批准应急预案；`LICENSE` 已发布；版本展示五处一致（`docs/ROADMAP.md:181-186`、`docs/QA-PLAN.md:843`） |

### 4.3 发行物（安装包 / 便携包 / 签名 / SBOM）

| 发行物 | 优先级 / 归属里程碑 | 形态与内容 | 当前状态与前置 |
| --- | --- | --- | --- |
| 四条构建配置 exe + sha256（`{i686, x86_64} × {manifest-installed, manifest-portable}`） | **M1 必交**（构建骨架与门禁验证） | `rust-uninstaller.exe`（安装模式 manifest）与 `rust-uninstaller-portable.exe`（`asInvoker`），每 job 产出 exe + sha256（`docs/QA-PLAN.md:159-170`、`docs/ARCHITECTURE.md:1496-1510`） | **尚未产出**：`build.rs`、双 manifest 与三 crate 清单已落盘（T07 代码完成），B1~B4 四条 release 构建因缺 Windows SDK（`kernel32.lib`/`rc.exe`）与 `dlltool` 无法链接（`docs/STATE.md` §3 第 1 条）；Q-08 已裁决（根 `VERSION` 唯一来源、build 号只注入不回写）；便携产物改名责任环节需在 CI/打包脚本明确（B-03）；Q-06 已裁决（M1~M5 未签名内部构建以 manifest + sha256 归档替代 `signtool verify`，B1 断言已按 T04 同步） |
| 标准安装版（Inno Setup 安装包） | **M5 必交**（P2，打包） | `installer/installer.iss` 生成，安装到 `Program Files`；快捷方式、卸载入口、可选右键「Install & Trace」、可选追踪服务、生成 `RemoveService.cmd`、卸载清理自建计划任务（`docs/USER-GUIDE.md:112-117`、`docs/ARCHITECTURE.md:1259`） | **缺失**：`installer.iss` 仅一行占位（`docs/ARCHITECTURE.md:379`），需补完整脚本与 `RemoveService.cmd` 生成逻辑（B-09/E-14） |
| 便携包（zip） | **M5 必交**（P2，打包） | zip 内含可执行文件、`portable.flag`、`README.txt`；数据与配置全在 `<exe_dir>\data\`，相对路径（`docs/USER-GUIDE.md:142-145`、`docs/FAQ.md:444`） | 依赖 FR-12 相对路径配置（M1 预留接口）与便携零注册表例外裁决（§7.5）；zip 内 exe 命名需在 §12 与 §15.4 统一 |
| 代码签名 | **M6 / GA 必交**（P0，NFR-08） | GA 版本代码签名，证书与构建环境隔离；发布产物附校验值与构建来源说明（`docs/PRD.md:500`、`docs/RISKS.md:179-182`） | 依赖 Q-06 证书与分发渠道裁定；M1~M5 允许未签名内部构建 |
| SBOM 与许可证清单 | **M6 / GA 必交**（P0，NFR-08；每里程碑归档趋势） | `cargo cyclonedx` 生成 SBOM，归档 `Cargo.lock`、exe、sha256、第三方 crate 许可证清单；禁止已知高危依赖（`docs/QA-PLAN.md:153`、`docs/PRD.md:499`） | 依赖 Cargo 工程与 `deny.toml`/`Cargo.lock` 落地 |
| `LICENSE` 与发布说明 | **M6 / GA 必交** | 用户裁决 D4：立即以 **Apache-2.0** 发布并同步 README 许可节与 `CHANGELOG.md`；发布说明列已知降级项与行为变更（`docs/ROADMAP.md:185`、`docs/ROADMAP.md:179`） | `LICENSE` 与根/三 crate 的 `license = "Apache-2.0"` **已落盘**（T03，`docs/TASKS.md:57`；`README.md:252` 许可节已同步）；发布说明仍随 M6 GA（`docs/QA-PLAN.md:843`） |
| 内核 minifilter 驱动签名 / WHQL、原生 ARM64 产物 | **P3 条件触发，可延后** | 仅在满足有效代码签名、兼容性验证与 BSOD 应急卸载路径时发布，不随 GA 必需路径分发（`docs/PRD.md:316`、`docs/RISKS.md:66-69`、`docs/ROADMAP.md:208`） | 不阻塞 M1~M6 |

---

## 5. 技术约束与限制条件

### 5.1 技术栈锁定项（不可协商）

| 项 | 锁定值 | 证据 |
| --- | --- | --- |
| 语言 / 工具链 | 全栈 Rust；`rust-toolchain.toml` 固定 `channel = "1.99"`、`components = ["rustfmt","clippy","rust-src"]`、`targets = ["x86_64-pc-windows-msvc","i686-pc-windows-msvc"]`、`profile = "minimal"`；`[workspace.package] rust-version = "1.99"`；MSRV 原取 `eframe 0.38.1` 的 1.95 与 `windows 0.101` 的 1.85 之高者，用户裁决 D2 上修至本机 1.99 | `.github/CONTRIBUTING.md:59-63`；`docs/ARCHITECTURE.md:1405-1417,1426-1431,1254` |
| GUI | `eframe 0.38`（实核 0.38.1）**显式 `default-features = false` + `features = ["glow","accesskit","default_fonts","links","system_fonts"]`**；**不得启用默认 `wgpu`**（0.38 起 `glow` 不再默认；wgpu 走 DX12/Vulkan，Win7 无后端）；配套 `egui 0.38`、`egui_extras 0.38`；无 WebView/Tauri/Node/Electron/前端运行时 | `docs/ARCHITECTURE.md:474-476,1175-1181,1346-1348`；`.github/CONTRIBUTING.md:34,132`；`README.md:135` |
| 平台范围 | 仅 Windows：Win7 SP1 / 8 / 8.1 / 10 / 11，x86 + x64，Win11 ARM64 通过 x64 模拟；明确不支持 macOS / Linux / XP / Vista；原生 `aarch64` 为 P3 | `docs/ARCHITECTURE.md:105-106,1254`；`docs/PRD.md:430-439`；`README.md:136` |
| 分发形态 | 单二进制 `rust-uninstaller.exe`（不拆 DLL、不装运行库、MSVC 静态 CRT）；安装版/便携版为**两条 cargo feature 构建配置**（非运行时切换）；便携产物 `rust-uninstaller-portable.exe` + `portable.flag` | `docs/ARCHITECTURE.md:229,1255-1260,1494-1507`；`docs/CLI-REFERENCE.md:56-59` |
| crate 分层 | `crates/uninstaller-core`（纯逻辑、零 Win32、零 `unsafe`，可在 Linux runner 单测）→ `crates/uninstaller-platform`（唯一允许 Win32/`unsafe`）→ `crates/uninstaller-app`（二进制 UI/CLI/单实例/托盘/`DbActor`）；`crates/uninstaller-driver` 为 P3，`[workspace] exclude`；Cargo 依赖 `app → core`、`platform → core`，运行期经 `core::provider` trait 回调 platform | `docs/ARCHITECTURE.md:222-229,394,1421-1424,1603,1611`；`docs/API-REFERENCE.md:52-59,309` |
| 存储 | `rusqlite 0.44` + `["bundled"]`（仅 app 持有连接；platform 侧为可选依赖 + feature `sqlite`，默认关闭；core 不依赖）+ `config.json`（UTF-8 无 BOM、不落绝对路径）+ 追踪 JSONL；WAL 打开后读取实际 `PRAGMA journal_mode` 返回值，非 `wal`（FAT32/exFAT/SMB）回退 `DELETE` 并记 Info；`busy_timeout = 5000`、写入事务内、幂等写入用 `ON CONFLICT DO UPDATE`（B-06） | `docs/ARCHITECTURE.md:481,946-962,1190-1195,960`；`docs/DATA-MODEL.md:968,970-980,982-989` |
| 版本单一来源与页脚 | 根 `VERSION`（`0.1.0`）为唯一源，`build.rs` 比对 `[workspace.package].version` 不一致即 `panic!`；展示 `V0.1.0· build <yymmddhhmm>`（当前 build `2612301639`）；`build.rs` 注入 `APP_VERSION`/`APP_BUILD_ID`；展示位为页脚 `app-version-footer`（与详情字段 `app-version` 不得同 id）、README 徽章与页脚、`CHANGELOG.md`、`log-viewer` 头部 | `README.md:3,141-145`；`docs/ARCHITECTURE.md:1462,1512-1516,997`；`docs/UI-UX-SPEC.md:159,589,610` |

**依赖版本与 feature 全集（取自 `docs/ARCHITECTURE.md:1346-1371`、`471-493`）**：`eframe 0.38`（`default-features=false`, `["glow","accesskit","default_fonts","links","system_fonts"]`）、`egui 0.38`、`egui_extras 0.38`、`windows 0.101`（pin 并提交 `Cargo.lock`，feature 全集见 `docs/ARCHITECTURE.md:1376-1400`，需补 `Win32_Security_Cryptography`）、`windows-core 0.101`、`windows-future 0.101`、`winreg 0.56`、`rusqlite 0.44`（`["bundled"]`）、`serde 1`（`["derive"]`）、`serde_json 1`、`thiserror 2`、`tracing 0.1`、`tracing-subscriber 0.3`、`tracing-appender 0.2`、`regex 1`、`time 0.3`、`image 0.25`（`["png","ico"]`）、`tray-icon 0.29`、`muda`（M1 锁版）、`sha2 0.10`、`crossbeam-channel 0.5`（app）、`parking_lot 0.12`、`embed-resource 3`（`[build-dependencies]`）、`egui_kittest 0.38`（app dev-dependency，`["accesskit"]`，M1~M2 非阻断、不进发布产物）。明确不采用 `tauri`、`wmi`（默认不启用）、`winapi`、`anyhow`（`docs/ARCHITECTURE.md:496`）。

### 5.2 可用运行环境与工具前置

| 前置 | 口径与证据 |
| --- | --- |
| Rust 1.99（D2） | `rustup` 固定 1.99，含 `rustfmt`/`clippy`/`rust-src`；不再 `rustup update`；`cargo test -p uninstaller-core` 可在任意平台（含 Linux runner）执行，`platform`/`app` 门禁须 Windows runner（`.github/CONTRIBUTING.md:59-67,140,171`；`docs/ARCHITECTURE.md:1417,1488`） |
| MSVC v143 / Windows SDK、Win7 API-set 约束 | 文档写「MSVC 生成工具（Visual Studio Build Tools）+ Windows SDK」与 `x86_64`/`i686-pc-windows-msvc`（`.github/CONTRIBUTING.md:62`；`README.md:154-157`）；实机现有 **MSVC v143**，具体版本与组件需在 README/CONTRIBUTING 固化。静态 CRT 由 `.cargo/config.toml` 的 `rustflags = ["-C","target-feature=+crt-static"]` 固定（不用 `RUSTFLAGS`）；Win7 需避免仅 Win8+ 存在的导入（`docs/ARCHITECTURE.md:1255,1451-1459`）。Win7 降级表见 `docs/ARCHITECTURE.md:1547-1566`：`GetDpiForWindow` → `GetDeviceCaps(LOGPIXELSX)`；`PrivateExtractIconsW`（`pszIcon: &[u16; 260]`）；`EnumServicesStatusExW(SC_ENUM_PROCESS_INFO)` → `EnumServicesStatusW`；嵌套 Job → `TerminateProcess`+Toolhelp；`StartupApproved` → `ToolManaged`；Appx 不可用。验证：`dumpbin /imports` + Win7 SP1 VM 冒烟 |
| bundled SQLite 的 C 编译器 | `rusqlite 0.44 ["bundled"]` 在构建期编译 SQLite C 源码，依赖 MSVC C 编译器与 Windows SDK，目标机无系统 SQLite 依赖，体积约 1~2MB（`docs/ARCHITECTURE.md:481,1193-1195,1258`）；core 不得依赖 `rusqlite`（B-10） |
| `embed-resource` 的 `rc.exe`/`cvtres.exe`/`mt.exe` | `embed-resource 3.x` 为 app `[build-dependencies]`，`build.rs` 嵌入 `.rc` 与二选一 manifest（`docs/ARCHITECTURE.md:493,1514-1517`）；B1 与 TC-PERM-001 用 `mt.exe` 导出 manifest 校验执行级别（`docs/QA-PLAN.md:163,599`）。须明确「`build.rs` 禁止执行外部程序」仅约束其自身逻辑，SDK 工具链调用属既有构建依赖（N-03） |
| Inno Setup 6 | 合成包 `ru-qa-studio` 用 Inno Setup 6 编译为 `ExampleStudio2026.exe`（`docs/QA-PLAN.md:268`）；项目 `installer/installer.iss` 负责安装、快捷方式、可选右键/追踪服务、`RemoveService.cmd`、卸载清理 `PendingDeleteCleanup`（`docs/ARCHITECTURE.md:379,1259`） |
| `windows` crate 自带绑定 | `windows 0.101` + `windows-core 0.101` + `windows-future 0.101` 提供 Win32/WinRT 绑定，无需 `windows-bindgen`/外部 winmd；feature 全集 22 项见 `docs/ARCHITECTURE.md:1376-1403`，以 `cargo check` 实测回写；唯一手写未公开接口为 `IStartMenuPinnedList`（`docs/ARCHITECTURE.md:478,536,1350`） |
| 质量门禁工具 | `cargo-deny`（`deny.toml`）、`cargo-audit`、`cargo-cyclonedx`、`cargo-llvm-cov`（依赖 `llvm-tools-preview`）、`signtool verify /pa /v`、`MpCmdRun.exe`、`pktmon`、`wevtutil gp`、`logman query providers`（`docs/ARCHITECTURE.md:1463-1489`；`docs/QA-PLAN.md:151-184,590`） |

### 5.3 性能要求（NFR-01 两阶段口径）

| 指标 | 目标与边界 | 证据 |
| --- | --- | --- |
| **两阶段口径** | **阶段 A** = 应用枚举（注册表/MSI/Appx）、去重合并与列表可交互，受「万级条目扫描 ≤3s」约束；**阶段 B** = 大小估算、图标提取与详情补全，异步后台执行、不设硬截止、不阻塞首屏与交互，完成后持久化进 `apps_cache`；F5 按两阶段推进，阶段 B 可被下次刷新取消、已完成部分复用 | `docs/PRD.md:415,422-424`；`docs/ARCHITECTURE.md:846-853,862-865` |
| 冷启动（缓存命中） | ≤2s，Win10 x64 SSD 1000 条样本 P95，**前提 `apps_cache` 命中（指纹一致且未超 7 天 TTL）** | `docs/PRD.md:413`；`docs/ARCHITECTURE.md:849,963`；`docs/DATA-MODEL.md:1208` |
| 首次无缓存冷启动 | ≤8s（放宽项，不设硬失败线，仅记录基准；实际值入 M1 基准报告） | `docs/PRD.md:414,423`；`docs/ARCHITECTURE.md:850` |
| 万级条目扫描（阶段 A） | ≤3s，缓存预热后 P95；3 视图并行枚举（每视图独立线程 + 1 协调线程上限），`RegQueryInfoKeyW` 预取子键/值数；MSI 与 Store 各设 3s 超时后异步补齐 | `docs/PRD.md:415`；`docs/ARCHITECTURE.md:848,855-859` |
| 阶段 B 上界 | 目录估算深度 ≤8、条目 ≤50_000、单次预算 2s，超限标 `size_is_estimated=true`；`recent_install`（≤30 天）属阶段 A 纯计算 | `docs/ARCHITECTURE.md:863,865`；`docs/DATA-MODEL.md:1161` |
| 图标 LRU | 仅可视区懒加载；内存 LRU ≤64MB（32px 列表 / 48px 详情两档 RGBA，按实际字节累计淘汰）；磁盘 PNG 缓存总量 ≤50MB、30 天未引用按 `icon_cache_key` 清除 | `docs/PRD.md:419-420`；`docs/ARCHITECTURE.md:852,864,1526`；`docs/DATA-MODEL.md:767,1210` |
| 搜索 / 帧率 / 阻塞 / 内存 | 搜索过滤 ≤100ms；UI 帧率 ≥30fps；主线程单次阻塞 ≤50ms；常驻内存 ≤300MB（万级条目含图标缓存） | `docs/PRD.md:416-419` |
| 事件与线程协议 | 单 UI 线程 + 扫描池 1+3 + 图标池 2 + 卸载执行 1 + 清理执行 1 + ETW 消费者 0~1 + 文件日志 1 + DbActor 1；`ScanEvent::Batch` 首批 ≤200、后续 ≤500；进度节流「每 100ms 或每 1% 先到者」≤10Hz；有界 channel `try_send` 满则丢中间进度保留 `Finished`；UI 每帧 `try_recv()` 全部后仅一次 `request_repaint()`，空闲不轮询 | `docs/ARCHITECTURE.md:402-413,417-439`；`docs/API-REFERENCE.md:182-188` |

### 5.4 兼容性要求（NFR-02 矩阵）

| OS | x86 | x64 | ARM64 | 已知降级 |
| --- | --- | --- | --- | --- |
| Win11 | — | 支持 | 支持（x64 模拟） | 深色模式、Store/MSIX 完整 |
| Win10 | 支持 | 支持 | 支持（x64 模拟） | 主力目标 / 性能基准机 |
| Win8.1 / 8 | 支持 | 支持 | — | Store Apps、`StartupApproved`、现代 ETW、嵌套 Job 支持 |
| Win7 SP1 | 支持 | 支持 | — | 无 Store 分组；ETW 退化 `NT Kernel Logger` 独占会话（被占用即明示不可用）；启动项禁用本工具托管；需 OpenGL ≥2.0；托盘待验证 |

证据：`docs/PRD.md:428-441`；`docs/ARCHITECTURE.md:105,1545-1564`；`docs/QA-PLAN.md:234-258`。

- **Win7 GL ≥2.0 与 RDP**：`glow` 需 OpenGL ≥2.0；无厂商驱动仅系统默认 GL 1.1、或 RDP 会话无法创建上下文时，**必须进入独立错误界面**（`docs/UI-UX-SPEC.md:368`），说明「系统图形驱动不支持 OpenGL 2.0」+ 三项建议（更新显卡驱动 / 改用本机会话 / 使用 CLI 参数）+「保存日志」，**不得白屏或静默退出**（`docs/ARCHITECTURE.md:1178`；`docs/RISKS.md:214-226`）。ENV-03（Win7 SP1 x64 + RDP）、ENV-04（仅 GL 1.1）为**负向环境，其「通过」定义为给出可读降级提示、不崩溃、不空白**（`docs/QA-PLAN.md:238-239,257,651-652`）。托盘须在 winit 事件循环线程创建，M4 前用最小样例在 Win7 SP1 x86/x64 实机验证，不可用降级「无托盘，仅主窗口」（`docs/ARCHITECTURE.md:592-597`；`docs/RISKS.md:222`）。
- **能力探测优先于版本号（ADR-010）**：`PlatformCapabilities` 缓存探测结果（`RoGetActivationFactory("Windows.Management.Deployment.PackageManager")`、`StartTraceW` 试探、`ITaskService::Connect`、`StartupApproved` 键存在性+可写探测、`TokenElevation`），写入 `log-viewer` 头部与日志；**禁止以版本号字符串比较代替**（`docs/ARCHITECTURE.md:1239-1244,1545-1564,997`）。
- **模式差异**：便携模式判据为「同级 `portable.flag` 或同级 `data/` 且进程 `asInvoker`」；`/install`、`/install_log`、`/uninstall_service` 不可用，不写 HKCU/HKLM、不注册服务/任务/右键（`docs/ARCHITECTURE.md:946-955`；`docs/CLI-REFERENCE.md:223-236`）；便携模式下任何管理员动作禁用并提示改用标准安装版（D6 零例外），不注册可热切换清理任务；拒绝 UAC 的只读降级仅适用 asInvoker 形态（D5）。

### 5.5 安全与既有规范

- **唯一写路径与 PolicyGateway**：`UI/编排 → CleanupPlanner（决策）→ PolicyGateway.precheck（校验）→ ProtectedOps（执行）→ Audit（记录）`；`PolicyGateway` 纯判定、无 I/O 副作用，`precheck` 在每次写前**重新执行**；`ProtectedOps` 入参须 `SafePath` / `SafeRegKey` 新类型（分层裁定见 E-11）；风险分级 6 条顺序 `risk.protected-hit` → `risk.system-tier` → `risk.shared-or-fuzzy` → `risk.traced-exact` → `risk.install-path-exact` → `risk.heuristic-other`；默认勾选 `selected = (risk == safe) && !locked && !matched_protected_publisher && !matched_user_exclusion`；内置保护白名单不可由用户解除；注册表删除前 `.reg` 备份失败即中止；二次确认等级 1/2/3（`docs/ARCHITECTURE.md:773-838`；`docs/API-REFERENCE.md:144`；`docs/DATA-MODEL.md:784-821`；`docs/PRD.md:454`）。
- **零遥测、无网络、无自动更新**：`AppConfig.telemetry.enabled` 恒为 `false`；除用户显式 `Ctrl+W`/`Ctrl+G` 浏览器跳转外无网络行为；单实例用命名管道，无 TCP/UDP 监听与出站连接；禁止运行时下载执行代码，无静默自动卸载与批量静默卸载开关；`build.rs` 禁止网络访问与执行外部程序（`docs/ARCHITECTURE.md:113,1517`；`docs/CLI-REFERENCE.md:270-271`；`docs/DATA-MODEL.md:1165`）。
- **clean-room**：仅参考公开功能分类与交互模式（CrystalIDEA Uninstall Tool v3.8.2），不复用名称、商标、图标、界面美术、文案、代码、私有文件格式、激活密钥体系与内核驱动二进制；README/发布说明含「非官方、无关联」声明（`README.md:245`；`.github/CONTRIBUTING.md:36,262`；`docs/RISKS.md:145-157`）。
- **依赖合规与签名**：仅 MIT/Apache-2.0/BSD 等宽松许可，`deny.toml` + `cargo deny check`/`cargo audit`/`cargo cyclonedx` SBOM + `Cargo.lock` 入库；GA 前 EV 代码签名（`signtool`），驱动独立签名流水线（`docs/ARCHITECTURE.md:496,1261`；`docs/RISKS.md:173-185`）。
- **源码拆分与命名/版本规范**：源代码**单文件 >200 行强制拆分、无例外**，按职责/关注点提取子模块并保持公开 API 稳定；单文件不得同时含 Win32 调用与业务规则判定；`unsafe` 仅允许 `uninstaller-platform` 且须 `// SAFETY:` 注释（`undocumented_unsafe_blocks = "deny"`）；禁止 `unwrap()`/`panic!` 作控制流（`unwrap_used = "deny"`）；标识符英文、注释/文档注释/提交说明简体中文；类型/枚举/trait `PascalCase`，函数/变量/模块/文件名 `snake_case`，常量 `SCREAMING_SNAKE_CASE`，UI 语义 id 与 CSS 类 `kebab-case`；33 个语义 id 集中 `crates/uninstaller-app/src/ui/ids.rs` 兼作 AccessKit 标识；禁止 emoji 作图标（`docs/ARCHITECTURE.md:390-394,1601,1613`；`.github/CONTRIBUTING.md:153-161`）。
- **i18n**：简体中文（默认）→ 繁体中文（台湾用语：設定/搜尋/網格/檔案/複製/匯入/資訊/網路）→ 英文；三语同键、缺失回退 `zh-CN` 并记 Debug、非法 `language` 枚举值回退 `zh-CN` 并记 Warn；键结构 `<域>.<对象>.<动作或状态>`，位置占位符 `{0}`/`{1}`，键只增不改；禁止硬编码界面文案（`docs/ARCHITECTURE.md:1587-1594`；`.github/CONTRIBUTING.md:162,239`）。
- **临时文件 / 产物 / 提交**：临时文件只放项目根 `.tmp/` 用完即删；长期产物写 `/reports/`、`/coverage/` 等已忽略目录；提交采用 Conventional Commits、description 简体中文 ≤50 字符、正文每行 ≤72 字符；M1 引入源码后每次修改（含纯文档）至少升一个 patch（新功能 minor、破坏性 major）并同步 `VERSION`、README 徽章/页脚、`CHANGELOG.md`；源码文件头 `// path vX.Y.Z` 只更新实际改动文件、禁止全仓库批量刷写；不做 squash；禁止占位 `TODO`/`TBD`（`.github/CONTRIBUTING.md:147,164,175,181-208,216`；`README.md:59`）。

---

## 6. 项目阶段划分、里程碑与时间预期

### 6.1 估算口径声明（假设，非承诺日期）

`docs/ROADMAP.md` 全文无日历日期，仅给出各 FR 的 Effort（人月，含设计、实现、单元与集成测试；`docs/ROADMAP.md:40`），14 项 FR 合计 **19.5 人月**（`docs/ROADMAP.md:45-58`；P3 内核 minifilter 驱动 4.0+ 人月不计入，`docs/ROADMAP.md:59`）。下表以 19.5 人月为基线，叠加显式标注的假设性配套投入（工程/CI/VM/夹具/回归/发布），按**「2 名全时工程师并行（≈2 人月/月，1 月≈4.33 周）」**折算相对周数；若 3 名全时工程师并行，总周期约缩短至 33~37 周。**上述周数均为规划估算假设，不是承诺日期、不含日历排期。**

### 6.2 M0~M6 阶段目标、交付物、退出条件、依赖与相对时间预期

| 阶段 / 版本 | 阶段目标与关键交付物（证据） | 退出条件（证据） | 依赖（证据） | Effort 基线与相对周数（假设） |
| --- | --- | --- | --- | --- |
| **M0 文档基线** `v0.1.0` | 16 份 `docs/*.md`（12 份核心基线 + `docs/PROJECT-KICKOFF.md`、`docs/TASKS.md`、`docs/STATE.md`、`docs/IMPLEMENTATION-SPEC.md`）+ `README.md` + `CHANGELOG.md` + `.github/CONTRIBUTING.md` + `PROMPT.md` + `VERSION` + `.gitignore` + `rust-uninstaller.code-workspace`；确认四项边界、FR/NFR 编号体系、AC、风险登记册与追踪矩阵（`docs/ROADMAP.md:117-121`） | 基线评审通过；版本号全局单一来源明确；无 TODO/TBD 占位符（`docs/ROADMAP.md:121`） | 无 | 已交付，源码人月 0 |
| **M1 列表扫描** `v0.2.0` | 四类分组应用列表、数据源扫描与去重、大小估算与图标缓存、即时模糊搜索与排序记忆、详情面板与四项跳转（Ctrl+R/E/W/G）、UAC 权限框架、简中文案基线、egui 应用骨架与配置存储（`docs/ROADMAP.md:123-126`） | 缓存命中冷启动 P95 ≤2s、万级阶段 A（缓存预热）P95 ≤3s、搜索 ≤100ms、帧率 ≥30fps、主线程阻塞 ≤50ms、常驻内存 ≤300MB；首次无缓存 ≤8s（放宽项，记基准）；阶段 B 异步不阻塞、图标 LRU ≤64MB；四类分组计数准确、F5 无崩溃；asInvoker 形态下只读可用（D5）；Win7/8.1/10/11 冒烟并登记降级项（`docs/ROADMAP.md:127-133`、`docs/QA-PLAN.md:112,821`） | M0 基线；T01~T03 已落盘（D2/D3/D4 已裁决并落地）与 §7.2 剩余工程解阻（B-03/B-04/B-06/B-09）；FR-13、配置存储、i18n 基线、平台抽象接口必须在 M1 定型（`docs/ROADMAP.md:108`）；FR-12 相对路径配置约束须在 M1 预留（`docs/ROADMAP.md:65,111`）；Win7 GL 1.1 / RDP 负向环境验证（`docs/QA-PLAN.md:238-239,651-652`） | FR 基线 **3.25 人月**（FR-13 0.75 + FR-02 0.5 + FR-01 1.5 + FR-03 0.5；`docs/ROADMAP.md:45-48`）+ 工程/CI/基准机/夹具假设 0.5~1.0 人月 → **约 8~10 周**（不含 P0 解阻） |
| **M2 卸载向导与残留清理** `v0.3.0` | 自带卸载器调用与超时控制、进程检测与终止提示、残留启发式扫描、风险分级与白名单、复核窗口两组清单、注册表 `.reg` 备份、占用检测与重启延迟删除队列、详细日志骨架（`docs/ROADMAP.md:135-137`） | 取消勾选 100% 不进入删除队列且日志可查；默认勾选严格等于 `safe && !locked`；损坏卸载器/超时/权限不足/占用四类异常有提示与日志；延迟删除队列重启后可复核；回归中系统关键路径零误删（`docs/ROADMAP.md:139-144`、`docs/QA-PLAN.md:113`） | M1 无 S1/S2 未关闭（`docs/QA-PLAN.md:113`）；FR-01/FR-13 已定型；**M2 残留模型必须预留 `source = traced` 字段**供 M4 FR-10 消费（`docs/ROADMAP.md:109`）；快照 VM 与黄金清单夹具复用 | FR 基线 **4.5 人月**（FR-04 2.0 + FR-05 2.5；`docs/ROADMAP.md:49,51`）→ **约 10~11 周** |
| **M3 强制删除 / 批量 / 日志导出** `v0.4.0` | Force Removal（服务/驱动/COM/文件关联/快捷方式/unpin）、多选与三种批量操作、HTML 报告、XML 残留清单、详细日志保存与级别配置（`docs/ROADMAP.md:146-148`） | 强制卸载不调用 `UninstallString`；unpin 在文件删除前执行；批量强制删除合并去重复核清单条目数准确；`Batch Remove Entries` 执行前后磁盘与注册表零变化；HTML 无卸载命令明文、XML 勾选状态与复核窗口一致、日志含每次尝试与错误码（`docs/ROADMAP.md:150-154`） | M2 退出条件达成；复用 FR-04/05 复核机制；**M3 评审决定是否将 `egui_kittest` 升为阻断**（`docs/QA-PLAN.md:197,204`） | FR 基线 **4.0 人月**（FR-08 1.0 + FR-07 1.0 + FR-06 2.0；`docs/ROADMAP.md:50,52-53`）→ **约 9~10 周** |
| **M4 启动项与追踪** `v0.5.0` | Startup Manager（Run 键/启动文件夹/任务计划/UWP、启停增删、来源跳转、批量）、Install Tracker ETW 基线（右键/托盘/主窗口入口、嵌套合并、追加追踪、Traced 标记）、`/install`、`/install_log`、`/uninstall_service` 与 `RemoveService.cmd`（`docs/ROADMAP.md:156-158`） | Win8+ 禁用状态与任务管理器「启动」页一致，Win7 按 `AC-11-1` 托管口径验证；典型安装后 `Traced` 与追踪残留可在复核窗口展示；嵌套安装不产生重复条目；ETW 不可用给出降级提示不崩溃；`/uninstall_service` 执行后服务不驻留且重复执行幂等（`docs/ROADMAP.md:160-165`） | M3 退出条件达成；**Win7 托盘最小样例验证结论已出（R-13）**（`docs/QA-PLAN.md:115,824`）；M4 固化 ETW 提供者 GUID 与 CLI 退出码数值集合；若 FR-10 在 Win7/Win8 验证未通过，按 `docs/ROADMAP.md:209` 降级为仅 Win10/11 | FR 基线 **4.5 人月**（FR-11 1.5 + FR-10 3.0；`docs/ROADMAP.md:53,58`）+ FR-14 三参数分摊假设 0.6 人月 → **约 11~12 周** |
| **M5 多语言 / 主题 / 便携 / 打包** `v0.6.0` | 简中→繁中→英回退链与语言持久化/枚举校验、明色/暗色/跟随系统主题、工具栏位置可调、便携模式与配置隔离、`/startup` 与 `/store_apps`、安装版与便携版打包（`docs/ROADMAP.md:167-169`） | 简中词条 100%，繁中术语抽检符合台湾用语，非法语言代码回退简中；便携模式运行前后系统注册表与服务列表差异为空，换盘符后偏好保留；五个公开 CLI 参数脚本化验证通过、单实例互斥生效；安装版与便携版在 Win7~11 矩阵可安装/可运行（`docs/ROADMAP.md:171-175`） | M4 退出条件达成；CFG/相对路径架构已在 M1 定型（`docs/ROADMAP.md:111`）；依赖 B1~B6 构建矩阵（`docs/QA-PLAN.md:159-173`） | FR 基线 **2.25 人月**（FR-09 1.5 + FR-12 0.75；`docs/ROADMAP.md:55,57`）+ FR-14 余两参数与打包假设 0.75 → **约 7~8 周** |
| **M6 稳定性与 GA** `v1.0.0` | 全量回归、性能与压力测试、权限与误删安全审计、崩溃隔离与日志完善、代码签名与发布产物、第三方依赖许可证清单与 SBOM、`LICENSE` 发布、发布说明（`docs/ROADMAP.md:177-179`） | 所有 P0 与 GA 范围 P1/P2 的 AC 100% 通过；NFR-01 达标、无 P0/P1 未关闭缺陷；GA 门槛风险均已缓解或有经批准应急预案；`LICENSE` 已发布并同步 README 许可节与 `CHANGELOG.md`；版本展示五处一致（`docs/ROADMAP.md:181-186`、`docs/QA-PLAN.md:843`） | M5 退出条件达成；**P3 内核驱动不纳入 v1.0 门槛，须给出决策结论**（`docs/ROADMAP.md:180,208`） | 无文档 Effort；假设 1.5~2.0 人月（全量回归/审计/签名/发布）→ **约 4~6 周** |

**总周期估算（假设、非承诺）**：FR 文档 Effort 合计 19.5 人月，含配套投入约 22~23 人月；2 名全时工程师并行约 **49~55 周（约 11~13 个月）**，另加 M1 开工前 P0 解阻前置约 1~2 周；3 名全时工程师并行约 **33~37 周（约 8~9 个月）**。范围裁剪触发条件：出现 ≥1 项 P0 阻塞缺陷或排期偏差 >20% 时，由主理人召集产品经理、架构师与 QA 评估裁剪，并回写 `docs/ROADMAP.md` 与 `docs/PRD.md` §8；**任何 P0 不得裁剪**（`docs/ROADMAP.md:206,211`）。

---

## 7. 探索性任务、风险点与待裁决项

### 7.1 M1 首周探索性任务（E-01~E-14）

| 任务 | 验证目标 | 具体方法 | 产出 | 阻塞谁 |
| --- | --- | --- | --- | --- |
| **E-01 Win7 SP1 + RDP + GL 1.1 实测** | 确认 `eframe 0.38.1` + `glow` 在 Win7 SP1 x86/x64、RDP 会话、仅系统默认 GL 1.1 时的实际 GL 版本、首屏可用性与崩溃表现 | 在 ENV-01/02/03/04 建快照 VM，用最小 eframe+glow 样例启动；记录 `glGetString(GL_VERSION)`、渲染帧率、日志与退出码；验证独立错误界面三项建议可见、无白屏/静默退出 | Win7 GL 实测记录表，并入 NFR-02 矩阵与 R-13 缓解验证；若 GL≥2.0 不可达则回写 PRD/ROADMAP 支持表述 | 工程师（GL 早检）、QA（ENV-01~04 冒烟）、M1 退出门禁 |
| **E-02 OpenGL 早检 API 落点** | 确定 `glGetString(GL_VERSION)` 解析主版本与上下文创建失败捕获的最早可执行落点 | 对比两方案：① `eframe::AppCreator` 的 `CreationContext::gl`（`glow::Context::get_parameter_string(gl::VERSION)`）在首帧前校验；② `run_native` 之前以 Win32 `wgl` 建临时隐藏上下文预检；确认 `UI-UX-SPEC §5.1` 渲染不可用态如何触发且保存日志可用 | `capabilities.rs` / `main.rs` 的 GL 早检落点决策与最小样例 | 工程师（M1 主路径）、QA（TC-COMPAT-003/004） |
| **E-03 `windows 0.101` feature 实测与 `muda` 版本 pin** | 把 `docs/ARCHITECTURE.md:1376-1400` 的 22 项 feature 跑通 `cargo check`/`cargo tree`，补 `Win32_Security_Cryptography`，确认 `Tdh*`/`StartTraceW`、`PrivateExtractIconsW` 绑定与 WinRT 命名空间；锁 `muda` 补丁版本 | 建最小 `uninstaller-platform` 骨架逐项 `cargo check`，按缺失提示增删 feature 并回写 §6/§15.1；`cargo tree -i muda` 确认传递版本并写入 `Cargo.toml`/`Cargo.lock` | 实测 feature 清单、`muda` 精确 pin、回写后的 §6/§15.1 | 工程师（全平台 Win32 代码）、GATE-06/07/08 |
| **E-04 `build.rs` 与 manifest 两条 feature 契约** | 验证 `manifest-installed`（默认）/`manifest-portable` 互斥报错、`embed-resource 3` 嵌入 `.rc` 与二选一 manifest、`VERSION` 比对与 `APP_VERSION`/`APP_BUILD_ID` 注入 | 建 `resources/app.manifest`（安装模式）、`resources/app.portable.manifest`（`asInvoker`）、`assets/app.ico`、`build.rs`；跑 B1~B6 含 B5 反向用例；用 `mt.exe` 导出清单断言执行级别；`dumpbin /imports` 核验 Win7 API-set | 可编译 `build.rs` + 两份 manifest + 4 构建矩阵通过记录 | 工程师（M1 首个可运行 exe）、QA（B1~B6、TC-PERM-001） |
| **E-05 `PlatformProvider`/`DbActor` 可编译 trait 定义** | 把名称级契约转为可编译 Rust 签名，消除 `PlatformError` 未定义、`clock()` 缺返回类型、斜杠缩写方法与 `StoreScanResult` 冲突 | 在 `core/src/provider.rs` 与 `core/src/db/mod.rs` 写完整 trait/类型，对齐 `CoreError` 层级；`app/src/state/db_actor.rs` 实现 `DbSink`；同步 `ARCHITECTURE.md` §7.1/§7.2 与 `API-REFERENCE.md` §3/§4/§6 | 可编译 trait 与 `FakePlatformProvider` 骨架 | 工程师（三 crate 实现）、GATE-02/03 |
| **E-06 `source_fingerprint` 与 DDL 修订** | 让 `apps_cache` 具备缓存失效指纹，支撑冷启动 ≤2s 与 TC-DB-009 | 在 `docs/DATA-MODEL.md:993-1013` 增列 `source_fingerprint TEXT NOT NULL`，定义组成为「各来源键数量 + `MachineGuid` + 应用版本」；修订 `PRAGMA user_version` 与迁移表；统一 DDL 枚举序列化名（B-06） | 修订后的 DDL + 迁移脚本 + 规则用例 | 工程师（`DbActor`/`ScanService`）、QA（TC-DB-009、TC-PERF-001） |
| **E-07 ETW GUID 核对** | 确认 `Microsoft-Windows-Kernel-File`、`Microsoft-Windows-Kernel-Registry` 的 GUID/关键字位与 Win7 `NT Kernel Logger` 会话行为 | 在 Win7/8.1/10/11 实机跑 `wevtutil gp ... /ge:true`、`logman query providers`，把常量固化到 `win/consts.rs`；实测随机会话名重试对 Win7 独占会话是否有效（N-05） | `win/consts.rs` 常量表与各版本字段覆盖记录 | 工程师（M4 ETW）、QA（TC-TRACE-003/004） |
| **E-08 `IStartMenuPinnedList` COM 声明** | 确认未公开接口 CLSID/IID `{a2a9545d-a0c2-42b4-9708-a0b2badd77c8}` 与 `RemoveFromList` vtable 槽位/参数签名 | 对照 Windows SDK `shobjidl_core.h`/`shobjidl.idl` 与 Win7/10/11 最小样例，验证客户端接口声明方式（`#[interface]` + `CoCreateInstance`/`QueryInterface`，非 `#[implement]`，见 N-06）；失败仅记 Warn | `shell/unpin.rs` 接口声明与 best-effort 验证结果 | 工程师（M3 强制卸载）、QA（AC-06-3） |
| **E-09 `PendingDeleteCleanup` 计划任务注册方** | 明确 `\rust-uninstaller\PendingDeleteCleanup`（`TASK_TRIGGER_BOOT`、`SYSTEM`、`/internal:pending-cleanup`）由谁注册、何时注册、与可选追踪服务解耦 | 对比 `docs/ARCHITECTURE.md:547,903-908`、`docs/CLI-REFERENCE.md:152,213-217`、`docs/ARCHITECTURE.md:1259`、`docs/RISKS.md:68` 四处职责；按「安装器 / 首次管理员启动 / 追踪服务安装」三案实测并裁定唯一注册方 | 注册方裁定 + 注册/卸载/回执冒烟记录 | 工程师（M2 延迟删除、M4 `/uninstall_service`）、QA、Inno Setup 脚本 |
| **E-10 UAC 权限模型裁定（B-01）** | 消除 `requireAdministrator` 与「拒绝 UAC 后只读模式」的运行期矛盾 | 用户裁决 D5 = 方案 A：安装版维持 `requireAdministrator`（拒绝 UAC 时 Windows 不创建进程），只读降级仅适用 asInvoker 形态；已同步 `PRD.md` FR-13/AC-13-1~3、`ARCHITECTURE.md` §6.6/ADR-006、`CLI-REFERENCE.md` §4、`UI-UX-SPEC.md` §4.10、`RISKS.md` R-05、`QA-PLAN.md` ENV-15 | UAC 权限模型裁定与文档回写 | **已闭环（D5 + T06）**：拒绝 UAC 时 Windows 不创建进程属系统行为，无需双 manifest 实测裁定；运行期实现与验证归 T13 |
| **E-11 `SafePath` I/O 边界与风险分级边界裁定（B-05）** | 明确 `SafePath`/`SafeRegKey` 构造在 core 还是 platform，以及纯判定与 Win32 路径复核如何落位 | 裁定「core 纯词法规范化 + platform `WinSafePath`（`GetFinalPathNameByHandleW`/重解析点逐级校验）」双层，或改写 §8 取消「构造即校验」；同步风险分级输入来源 | 类型边界与 trait 签名裁定 | **已闭环（T06）**：core 纯词法 `SafePath`/`SafeRegKey` + platform `WinSafePath::verify` 双层；风险分级唯一权威 `docs/DATA-MODEL.md` §3.3 |
| **E-12 `core`/`rusqlite` 依赖与 `core/src/version.rs` 注入裁定（B-10）** | 确定 core 是否依赖 `rusqlite`、如何获得 `APP_VERSION`/`APP_BUILD_ID` | 实测 Linux runner 下 core 引入 `rusqlite ["bundled"]` 的后果；裁定 core 零 `rusqlite`，版本取自 `CARGO_PKG_VERSION` 或 core 自有 `build.rs`；统一 build 号仅由 app `build.rs` 注入、不回写 `VERSION` | 依赖归属与版本注入裁定 | **已闭环（T06）**：core 零 `rusqlite`（经 `DbSink` 抽象），版本与 build 号由 `build.rs` 注入且不回写 `VERSION` |
| **E-13 QA 门禁编号对齐（B-08）** | 统一 `docs/QA-PLAN.md` §1 QG 表与 §3.2/§3.3 的 GATE/B 编号 | 逐项核对 `QA-PLAN.md:48-55`、`QA-PLAN.md:146-173`、`ARCHITECTURE.md:1463-1489`；裁定性能/兼容门禁编号（T04 已裁定：不设 `GATE-09`/`GATE-10`，性能与兼容归 §6.18/§6.19 与 §8.1 里程碑门禁）并同步三份文档 | 对齐后的门禁编号表 | **已闭环（T04）**：`docs/QA-PLAN.md` §1.1 门禁位置列按语义重写、§3.2 声明「不设 `GATE-09`」 |
| **E-14 `installer.iss` 骨架与 Inno Setup 6 冒烟（B-09）** | 补齐 `installer/installer.iss` 一行占位，使安装/卸载清理可被验证 | 按 `docs/ARCHITECTURE.md:379,1259` 与 `docs/QA-PLAN.md:179` 编写脚本，用 Inno Setup 6 编译并安装/卸载冒烟；与 E-09 联动 | 可编译 `installer.iss` + 安装/卸载报告 | M1 冒烟与 M5 交付；不阻塞首行代码 |

### 7.2 P0 解阻清单（B-01~B-10）

| # | 阻塞项 | 证据 | 影响里程碑 | 解阻动作 | 第一行代码前？ |
| --- | --- | --- | --- | --- | --- |
| **B-01** | UAC 权限模型矛盾：`requireAdministrator` 被拒绝时进程不创建，但 `docs/ARCHITECTURE.md` §6.6（原 `ERROR_CANCELLED` 只读分支）、`docs/CLI-REFERENCE.md` §4、`docs/RISKS.md` R-05 曾要求「拒绝后只读」 | `docs/ARCHITECTURE.md:568-573,1496`；`docs/PRD.md:373,375,381`；`docs/USER-GUIDE.md:121-124` | M1（FR-13/AC-13-2/13-3），延后污染 M4/M5 | **已闭环（D5 + T06）**：PRD/ARCH/CLI/UI/RISKS/QA 已按方案 A 回写 | 是（**已解阻**：D5 + T06 已回写） |
| **B-02** | `PlatformProvider`/`DbActor` 接口契约名称级，`PlatformError` 未定义、方法缩写、`StoreScanResult` 冲突 | `docs/ARCHITECTURE.md:605-620,649,761-762`；`docs/API-REFERENCE.md:100-117,152-154,217-225` | M1（三 crate 骨架） | **已闭环（T06）**：trait 与类型统一（`Result<T, CoreError>`、`StoreScanOutcome`、`DbSink` 抽象），`docs/API-REFERENCE.md` §3 与 `docs/ARCHITECTURE.md` §7.1 逐字一致 | 是（**已解阻**：T06 统一 trait，T07/T08 已按签名落码） |
| **B-03** | Cargo 三 crate 清单与 resources 缺失；`build.rs` 首日即需 manifest 与 ICO | `docs/ARCHITECTURE.md:1421-1450,337-341,381,1490-1517` | M1 首日（B1~B6） | **代码完成（T07）**：三 crate 清单、`build.rs`、`resources/app*.manifest` 与 `assets/app.ico` 已落盘，架构侧依赖方向已由 T06 更正（`platform → core`、`app → core`、`app → platform`）；B1~B4 链接与 B6 产物校验待 Windows SDK（`docs/STATE.md` §3 第 1 条） | 是（**已解阻（代码侧）**；B1~B4 判据待 SDK） |
| **B-04** | `apps_cache` 缺 `source_fingerprint` 列，冷启动缓存命中判据落空 | `docs/ARCHITECTURE.md:963`；`docs/DATA-MODEL.md:993-1013,1208`；`docs/QA-PLAN.md:686` | M1（冷启动 ≤2s、TC-DB-009） | **设计侧已闭环（T06）**：`apps_cache`/`startup_cache` DDL 已增 `source_fingerprint TEXT NOT NULL` 与索引、写入改 `ON CONFLICT(id) DO UPDATE`；迁移与夹具实测归 **T10** | 是（设计侧已闭环；DDL 迁移与夹具实测归 T10，**未完成**） |
| **B-05** | `SafePath` 构造即 I/O 校验 vs `PolicyGateway` 纯判定冲突；风险分级表与 DATA-MODEL 冲突；`locked` 自相矛盾 | `docs/ARCHITECTURE.md:773,795-800,821-827`；`docs/API-REFERENCE.md:111,144`；`docs/DATA-MODEL.md:790-795,814,818-819` | M1（trait 定型）、M2（写路径与误删防护） | **已闭环（T06）**：E-11 双层裁定 + `docs/DATA-MODEL.md` §3.3 统一风险表（含 `locked` 列），等级 3 仅适用 `critical && !locked`，默认勾选 `(risk == safe) && !locked` | 是（**已解阻**：T06 双层裁定 + `docs/DATA-MODEL.md` §3.3 风险表统一） |
| **B-06** | DDL 枚举序列化冲突与 `INSERT OR REPLACE` 级联删除风险 | `docs/DATA-MODEL.md:1028,1056-1072,1063,1114,1176`；`docs/ARCHITECTURE.md:960` | M1（DDL 与 `DbActor` 序列化） | **部分闭环（T06）**：缓存写入已改 `ON CONFLICT(id) DO UPDATE`；枚举 `snake_case` 序列化与 `trace_records` 列迁移归 **T08/T10** | 是（缓存写入已闭环；枚举 `snake_case` 序列化与 `trace_records` 列迁移归 T08/T10，**部分未完成**） |
| **B-07** | 便携零注册表与 `MoveFileExW` 写 `PendingFileRenameOperations`、Win7 托管写 `HKCU\...\DisabledStartup`、备份硬编码 `%LOCALAPPDATA%` 冲突 | `docs/PRD.md:220,337,355,361`；`docs/ARCHITECTURE.md:834,939,955`；`docs/QA-PLAN.md:573,579` | M1（接口定型）、M4/M5（便携验收） | **已闭环（D6 + T06）**：零例外硬约束已回写（便携不写 `HKCU`/`HKLM`/服务/计划任务、废除 `/internal:apply-op`）；`PlatformCapabilities.portable_mode` 分支与禁写规则实现归 **T13** | 是（**已解阻**：D6 + T06 零例外回写；`PlatformCapabilities.portable_mode` 分支归 T13） |
| **B-08** | QA 门禁错配：`GATE-09` 引用 4 次未定义、QG 位置列错配、L1/L5 标错、ENV/夹具/性能埋点缺口 | `docs/QA-PLAN.md:48-55,91-96,112,234-306,346-357` | M1 CI 搭建、全里程碑退出判定 | **已闭环（T04）**：门禁编号、QG 位置列、GATE-09 悬空、B1 签名断言与 D5/D6/D7 口径均已修正；ENV SOP、性能埋点与黄金清单随 T15/T16（D11） | 是（**已解阻**：T04 门禁编号与 QG 位置列已对齐） |
| **B-09** | `installer.iss` 仅一行，服务名/启动参数、Shell 右键、计划任务注册方、`RemoveService.cmd`、静默部署全缺 | `docs/ARCHITECTURE.md:379,1259`；`docs/PRD.md:320,326`；`docs/CLI-REFERENCE.md:147-162` | M1 冒烟、M4 服务卸载、M5/M6 发布 | E-14 补 `docs/INSTALLER-SPEC.md` 与 `installer.iss`；E-09 裁定任务注册方 | 否（**D12 已裁决：M1 不包含**，随 M5 的 T21 落地） |
| **B-10** | `core`/`rusqlite` 依赖冲突、`core/src/version.rs` 跨 crate 注入不连通、build 号回写与 `VERSION` 单一来源冲突 | `docs/ARCHITECTURE.md:244,1256,1353,1512-1517,1603`；`docs/PRD.md:611` | M1（首个可编译工作区、B6 版本一致性） | **已闭环（T06）**：core 零 `rusqlite`（`DbSink` 抽象）、版本与 build 号由 `build.rs` 注入且不回写 `VERSION`（`docs/ARCHITECTURE.md` §15.4） | 是（**已解阻**：T06 core 零 `rusqlite`、build 号只注入不回写） |

### 7.3 风险登记册（R-01~R-13）与 GA 门槛

| R | 等级 / 责任人（`docs/RISKS.md:25-39`） | 影响里程碑 | 缓解动作（含证据） |
| --- | --- | --- | --- |
| R-01 误删系统关键项 | 高 / 架构师 | M2 起每里程碑，GA 门槛 | 三级风险分级 + 默认仅 `safe && !locked` + 内置保护表不可解除 + `.reg` 备份失败即中止 + 快照 VM 破坏性用例（先解 B-05/B-06） |
| R-02 内核 minifilter 签名/BSOD | 高 / 工程师、主理人 | P3 条件触发，GA 前须「已缓解」或批准应急预案 | ETW 为主、`TraceEnhancer` 可插拔、`uninstaller-driver` 在 `[workspace] exclude` |
| R-03 卸载器挂起 | 中 / 工程师 | M2 | `CREATE_SUSPENDED → AssignProcessToJobObject → ResumeThread`、默认 600s 超时、剩余 30s 三选项（默认动作已按 **D7** 裁决：不自动执行破坏性动作、用户未响应时暂停等待、破坏性按钮不默认聚焦，§7.5.1） |
| R-04 重启延迟删除失败 | 中 / 工程师 | M2~M4 | 文件级 `MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`，目录走 `pending_deletes` + `PendingDeleteCleanup` 自底向上删空目录 + 回执（先解 E-09） |
| R-05 UAC 拒绝/提权失败 | 中 / 工程师 | M1 起，M5 便携 | 两条构建配置（双 manifest 已落盘，T07）、权限检测前置、错误映射「操作+对象+错误码+建议」（口径已按 **D5 方案 A** 定稿，E-10 已闭环） |
| R-06 版本与 ARM64 差异 | 高 / QA、工程师 | M1~M6，GA 门槛 | NFR-02 矩阵 + 能力探测 ADR-010 + 降级明确提示 |
| R-07 图标提取与译文质量 | 中 / 产品经理、工程师 | M1 图标缓存，M5 i18n | 多来源图标提取 + 分组默认图标 + LRU 64MB；简中全量基线 + 繁中台湾用语人工审校 |
| R-08 clean-room 合规 | 高 / 产品经理、主理人 | 全里程碑，GA 门槛 | 独立命名/视觉/文案/格式、SBOM+许可证清单、README 非关联声明 |
| R-09 性能退化 | 中 / 工程师、QA | M1 起每里程碑 | 两阶段扫描、后台池、虚拟滚动、可视区懒加载、LRU ≤64MB、NFR-01 基准回归 |
| R-10 代码签名与依赖漏洞 | 高 / 主理人 | M6 GA，GA 门槛 | GA 前 EV 签名、宽松许可白名单、`cargo deny/audit/cyclonedx`、禁止运行时下载执行代码 |
| R-11 范围蔓延 | 中 / 产品经理、主理人 | 全里程碑 | 需求以 PRD FR 为准、按 `docs/ROADMAP.md` 裁剪顺序、偏差 >20% 触发裁剪评审 |
| R-12 日志/报告泄露 | 低 / 工程师 | M3 导出，M5 便携 | HTML 不含卸载命令明文、命令行敏感参数值 `***`、路径用户名 `%USER%`、不记录窗口标题 |
| R-13 Win7 图形后端与托盘 | 高 / 工程师、QA | **M1 首周实测**、M4 托盘、M6 GA 门槛 | E-01/E-02 GL 早检与独立错误界面；M4 前托盘最小样例 + `Shell_NotifyIconW` 兜底或降级无托盘 |

**GA 门槛（"高"等级风险须「已缓解」或「经批准的应急预案」，`docs/RISKS.md:244`）**：R-01、R-02、R-06、R-08、R-10、R-13。

### 7.4 新发现的技术矛盾（N-01~N-07）

| 编号 | 矛盾 | 证据 | 建议裁定 |
| --- | --- | --- | --- |
| N-01 | `PlatformProvider` 体系声明返回 `Result<T, PlatformError>`，但错误层级无 `PlatformError` | `docs/ARCHITECTURE.md:605`；`docs/API-REFERENCE.md:102,217-225` | 统一为 `Result<T, CoreError>`，不设 `PlatformError`（**已闭环，T06**） |
| N-02 | 类图 `ConfigService --> DbActor`、`ScanService --> DbActor` 让 core 依赖 app 的 `DbActor` | `docs/ARCHITECTURE.md:761-762,1603`；`docs/API-REFERENCE.md:54,309` | 类图改为 `--> DbSink`，`DbActor ..|> DbSink`（**已闭环，T06**） |
| N-03 | `build.rs`「禁止执行外部程序」与 `embed-resource` 调用 `rc.exe`/`cvtres.exe`/`mt.exe` 口径冲突；§12 build 号回写与 §15.4 `VERSION` 单一来源冲突 | `docs/ARCHITECTURE.md:493,1255-1256,1512-1517` | 明确禁令仅约束 `build.rs` 自身逻辑；build 号只注入不回写（**已闭环，T06**） |
| N-04 | `rusqlite ["bundled"]` 同时标为 app/core 依赖破坏 core「纯 Rust crate」约束；`core/src/version.rs` 需要 `build.rs` 但 core 未列 | `docs/ARCHITECTURE.md:1355,224,244,337,1603` | 见 B-10/E-12（**已闭环，T06**：core 不依赖 `rusqlite`） |
| N-05 | ETW 会话冲突两处不一致：§6.7「随机会话名重试 2 次」vs §9.4/§15.5 Win7 `NT Kernel Logger` 独占会话「被占用即不可用、不重试」 | `docs/ARCHITECTURE.md:584,920,1552` | 按会话类型分流：Win8+ 可重试 2 次；Win7 不重试，直接明确提示与错误码（**已闭环，T06**） |
| N-06 | `windows-core 0.101` 用途写为「`#[implement]` 宏」，但该宏用于实现 COM 服务端而非调用 shell32 未公开接口 | `docs/ARCHITECTURE.md:478,536,1350` | E-08 实机验证后改为客户端接口声明（`#[interface]` + `CoCreateInstance`/`QueryInterface`） |
| N-07 | `ProtectedOps` 签名（§7.1/API §3.1）与 `PolicyGateway` 入参要求（`SafePath`/`SafeRegKey`）及 `CleanupItem.path_or_key: String` 三处类型边界不一致 | `docs/ARCHITECTURE.md:773,616`；`docs/API-REFERENCE.md:111`；`docs/DATA-MODEL.md:274` | 与 B-05/E-11 合并裁定（**已闭环，T06**：三处类型边界统一为 `SafePath`/`SafeRegKey` + `ProtectedOps` 新类型签名） |

### 7.5 裁决事项与开工前置（D5~D8 已于 2026-12-30 全部裁决）

#### 7.5.1 裁决清单（原待裁决项，现状如下）

| ID | 问题与冲突证据 | 候选方案与推荐 | 阻塞范围 | 责任人与回写目标 |
| --- | --- | --- | --- | --- |
| **Q-11（新增，P0；已裁决 → D5 = 方案 A）UAC 权限模型** | `docs/PRD.md:373` 的 `requireAdministrator` 与 `docs/PRD.md:375,381`「拒绝 UAC 后程序仍可启动只读」不可同时成立；`docs/ARCHITECTURE.md:570` 的 `ERROR_CANCELLED(1223)` 分支不可达；Q-09 已裁定**不做运行期降权**（`docs/PRD.md:612`） | **已裁决：方案 A**（原产品侧推荐）——安装版维持 `requireAdministrator`（不破坏 AC-13-1 与 QA B1/TC-PERM-001），将「拒绝 UAC 后只读」限定为 `asInvoker` 形态（便携版、非管理员组登录、策略禁止提权），改写 AC-13-2 与 USER-GUIDE/FAQ。**方案 B（已否决）**：安装版改 `asInvoker` + 启动早期 `ShellExecuteExW(runas, 自身, "--elevated")` 自提权，拒绝时当前进程进只读，同时保留 AC-13-1 与 AC-13-2 原义，但需改 AC-13-1、B1/TC-PERM-001 与 `ARCHITECTURE.md` §15.4。**采纳方案 A 并已完成回写**（`docs/PRD.md` §8 Q-11 与 AC-13-1~3、`docs/ARCHITECTURE.md` §6.6/ADR-006、`docs/CLI-REFERENCE.md` §4、`docs/UI-UX-SPEC.md` §4.10、`docs/RISKS.md` R-05、`docs/QA-PLAN.md` §6.16/ENV-15，T05/T06）；方案 B 因需引入自提权第二进程且与 D6 冲突不予采用。 | **已闭环**（原阻塞 FR-13、NFR-03、AC-13-1~3、TC-PERM-001/002、ENV-15、USER-GUIDE §2.1/§2.5、FAQ Q-01/Q-02） | 用户裁决 D5 → 已完成回写（PM 改 PRD/USER-GUIDE/FAQ，架构改 ARCH/CLI/UI/QA）；运行期实现与验证归 T13 |
| **新增：便携零注册表例外（已裁决 → D6：零例外硬约束）** | FR-12「零注册表、差异为空」（`docs/PRD.md:355,361`、AC-12-1、QA S1 红线）对撞 FR-13 提权 `/internal:apply-op` 写 HKLM、FR-05 `MoveFileExW` 写 `PendingFileRenameOperations`、FR-11 Win7 托管写 `HKCU`（`docs/PRD.md:220,337,374`） | **已裁决：零例外**——便携版主进程与提权子进程均不得写 HKCU/HKLM、系统服务与计划任务；需管理员权限的动作在便携模式下禁用并提示改用安装版；**废除 `/internal:apply-op`** 提权写入路径（`docs/CLI-REFERENCE.md` §3.1 改为「已废除」、`docs/API-REFERENCE.md` §3.1 `ElevationProvider` 删 `run_elevated_op`），`MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)` 仅安装模式可用；已回写 USER-GUIDE §2.5、FR-12/FR-13 与 Q-12、`docs/ARCHITECTURE.md` §6.6/§9.3、`docs/UI-UX-SPEC.md` §4.10、`docs/QA-PLAN.md` TC-PERM-004/TC-SAFE-011 | **已闭环**（原阻塞 M1 接口定型、AC-12-1、TC-PORTABLE-007） | 用户裁决 D6 → 已完成回写（T05/T06）；实现与便携打包归 T13/T21 |
| **新增：partial_path 处置（已裁决 → D7）** | PRD/FAQ 称「仅展示、默认不勾选、人工核对后可手动勾选」（`docs/PRD.md:321,325,642`、`docs/FAQ.md:224`），但 `docs/DATA-MODEL.md:909` 称「`resolved=false` 不进入清理清单、不出现在 `item`、不计入 `totals.items`」 | **已裁决：按推荐方案**——强制 `partial_path` 项 `risk >= caution`（默认 `caution`，系统路径升 `critical`），生成 `CleanupItem{selected:false}` 允许人工勾选并走等级 2/3 确认，已回写 `docs/DATA-MODEL.md` §4.2/§2.6、`docs/ARCHITECTURE.md` §9.4 与 `docs/PRD.md` Q-13（T05/T06）；`totals.items` 计入、`totals.selected` 不计入 | 已闭环（M2 预留 `source=traced`、M4 FR-10/AC-10-3 按此口径） | 用户裁决 D7 → 已完成回写；实现归 T18 |
| **新增：卸载器超时默认动作（已裁决 → D7）** | 默认 600s（60~3600 可配），超时弹三选项（`docs/PRD.md:197,205`），但用户不响应时的默认分支未定义；`docs/ARCHITECTURE.md:458`「GUI 卸载器不做自动超时静默等待」与 `453-455` 自相矛盾 | **已裁决：按推荐方案**——超时弹窗无默认聚焦破坏性按钮（对齐 NFR-04），用户未响应时暂停等待；「终止卸载器」为推荐项但不默认聚焦，转强制删除须显式选择；`WaitForInputIdle` 仅用于首帧记录、不改变超时策略 | 已闭环（M2 FR-04 超时状态机按此口径） | 用户裁决 D7 → 已完成回写（`docs/PRD.md` Q-14/AC-04-2、`docs/ARCHITECTURE.md` §5.4/§9.2、`docs/API-REFERENCE.md` §2/§5.2、`docs/QA-PLAN.md` TC-UNINSTALL-002）；实现归 T18 |
| **Q-04** | `Batch Uninstall` 是否维持「仅 Store Apps」（`docs/PRD.md:258,607`） | **维持现状**：不扩展至普通桌面应用，桌面应用批量统一走 `Batch Force Removal` | 仅 FR-07 范围与 M3 工作量；不阻塞 M1/M2 | **已裁决（D8）**：维持现状，已回写 `docs/PRD.md` §8 |
| **Q-06** | 代码签名证书与分发渠道（`docs/PRD.md:609`、`docs/RISKS.md:173-185`） | **GA 前取得证书；M1~M5 未签名内部构建 + sha256**；同步修改 QA-PLAN B1 的 `signtool verify` 断言为「有签名构建时校验、未签名以 manifest 与 sha256 替代」 | 不阻塞 M1 编码；阻塞 B1 门禁断言、M5 打包与 M6 GA | **已裁决（D8）**：GA 前取得证书、M1~M5 未签名内部构建 + sha256；B1 断言已按 Q-06 同步（T04） |
| **Q-07** | 繁中/英文词条产出与审校（`docs/PRD.md:610`） | **维持人工审校**：简中全量基线随 M1，繁中台湾用语按术语表审校，缺失回退简中并记 Debug | 不阻塞 M1；阻塞 M5 FR-09/AC-09-2 | **已裁决（D8）**：维持人工审校，已回写 `docs/PRD.md` §8 |
| **Q-08** | build 号生成与同步机制（`docs/PRD.md:611`） | **根 `VERSION` 为唯一来源**：`build.rs` 比对 `[workspace.package].version`，不一致即 `panic!`；build 号优先 `BUILD_ID`、否则 UTC `yymmddhhmm`，仅注入展示层、不回写 `VERSION`；README 徽章/页脚与 CHANGELOG 随版本同步 | 已闭环裁定（T06 已在 `docs/ARCHITECTURE.md` §15.4 写入「只注入不回写」契约） | **已裁决（D8）**：根 `VERSION` 唯一来源；实现归 T07 |

#### 7.5.2 M1 开工前置清单（必须逐项闭环）

1. **需求裁决（已完成，T05）**：D5 = Q-11 方案 A、D6 便携零例外、D7 = `partial_path`/超时默认动作、D8 = Q-04/06/07/08 已裁决，AC-05-2 已回写为 `safe && !locked`（`docs/PRD.md` §8）。
2. **架构与工程解阻（裁定已完成，T06）**：B-01~B-07、B-10 的架构侧裁定已落地到 `docs/ARCHITECTURE.md`/`docs/API-REFERENCE.md`/`docs/DATA-MODEL.md`；E-04~E-06 的工程落地（三 crate 清单、`resources/`、DDL 迁移与夹具）归 T07~T10。
3. **QA 解阻（编号与口径已完成，T04）**：B-08 的门禁编号与 QG 语义已对齐（`docs/QA-PLAN.md` §1.1/§3.2~§3.4/§8.1）；ENV SOP、性能埋点、黄金清单与 40 条用例配方随 T15/T16（外部环境依赖 D11）。
4. **首周实测（待工程师执行）**：E-01/E-02 Win7 GL 实测与早检落点（T15）、E-03 feature 实测与 `muda` pin（T09）。

---

## 8. 输出要求：成果、结构与可交付完成度

### 8.1 本规格书自身的可交付标准（Done 判据）

- [ ] 八项要求齐备：项目目标与核心范围、关键需求与验收标准、目标用户与使用场景、交付物与优先级、技术约束与限制条件、阶段划分与里程碑时间预期、探索性任务与风险点、输出要求与完成度；全部带 `文件:行号` 证据。
- [x] 忠实呈现：如实列出 B-01~B-10、N-01~N-07 与执行级零验证，不表述为「全绿」；原 Q-11 两案并列、GATE-09 悬空、QG 错配三项已由 D5 与 T04 闭环（§7.5、§7.2）。
- [x] 数字一致：FR-01~14、NFR-01~08、56 AC、184 用例、21 域、33 语义 id、16 份 `docs/` 文档（全仓库 Markdown 20 份）+ 工作树 122 个文件（文档侧 23 + 工程侧 99）、19.5 人月、GATE-01~08、QG-01~08、ENV-01~16、B1~B6、R-01~R-13 与仓库一致。
- [ ] 假设显式标注：所有相对周数/人月标注「规划估算假设、非承诺日期」并给出计算基数。
- [ ] 无 `TODO`/`TBD`/`待补充`/空表格；不确定内容写明「存疑 + 验证方法」（`docs/ROADMAP.md:121`、`.github/CONTRIBUTING.md:208`）。
- [ ] 版本展示与仓库一致：`V0.1.0· build 2612301639`；不新增未定义门禁引用。

### 8.2 成果清单与目录结构

#### A. 文档组织规范与当前文档构成（`docs/` 16 份、全仓库 Markdown 20 份）

当前全仓库 20 份 Markdown = `docs/` 下 16 份 + `README.md` + `CHANGELOG.md` + `.github/CONTRIBUTING.md` + `PROMPT.md`（`README.md` 文档索引节；`PROMPT.md` 为接力执行指令，非产品文档）；本规格书紧随 12 份核心基线之后落盘；`docs/IMPLEMENTATION-SPEC.md` 为第 16 份（§0~§5 产品侧 + §6~§10 技术侧）。 工作树另含 M1 工程落码的 99 个工程文件（布局见下表 B 与 `README.md`「仓库结构」），合计 122 个文件。

```text
docs/ （12 份核心基线 + PROJECT-KICKOFF.md + TASKS.md + STATE.md + IMPLEMENTATION-SPEC.md，共 16 份）
  PROJECT-KICKOFF.md     # 本文件：项目启动规格书（目标/范围/需求/约束/里程碑/风险/交付标准）
  PRD.md                 # 唯一需求来源：FR-01~14、NFR-01~08、AC-01-1~AC-14-4（56 条）
  ROADMAP.md             # MoSCoW+RICE、依赖图、M0~M6、退出条件、裁剪策略
  RISKS.md               # R-01~R-13 风险登记册
  ARCHITECTURE.md        # 架构、crate 布局、并发、策略网关、ADR-001~010、§15 M1 启动基线
  DATA-MODEL.md          # 类型/枚举、分组与风险规则、导出格式、DDL、§8 字段级示例
  UI-UX-SPEC.md          # 布局、快捷键、确认阶梯、视觉 token、§10 33 个语义 id
  QA-PLAN.md             # 11 章、184 用例、质量门禁、ENV-01~16、追踪矩阵
  USER-GUIDE.md          # 规划稿：安装/配置/使用/隐私/故障排查
  FAQ.md                 # 规划稿：27 条问答、10 组
  CLI-REFERENCE.md       # 设计期参考：5 公开参数 + 2 内部参数
  API-REFERENCE.md       # 设计期参考：crate 公开面与数据契约
  EXAMPLES.md            # 规划示例：配置/便携/CLI/管理员脚本/数据格式/安全反例
  TASKS.md               # 唯一任务清单：M0~M6 任务（M1 T01~T16、M2~M6 T18~T22）、已完成区 T17/T23/T05/T04/T06/T01~T03、受阻任务 T07/T08/T09/T10 卡点、验收判据与待裁决登记 D1~D12
  STATE.md               # 项目状态：当前里程碑与阶段、本轮进展、已知坑、下一步与裁决状态（只保留最近一轮）
  IMPLEMENTATION-SPEC.md # 实施上下文规格书：§0~§5 产品侧（产品经理）+ §6~§10 技术侧（架构师），§9 交付物与验收标准
README.md                # 项目简介、文档索引、按角色阅读路径、版本规范、合规声明
PROMPT.md                # 项目接力执行指令：每轮循环、验收命令 V1~V5、停止条件与输出格式（非产品文档）
CHANGELOG.md             # Keep a Changelog，记录 [0.1.0] 与 [Unreleased]
.github/CONTRIBUTING.md  # 贡献指南：环境、门禁、目录、编码/测试/提交/PR/文档规范
```

组织规范：每份文档必须有**文档信息表**（路径、版本、展示 `V0.1.0· build 2612301639`、状态、责任人、关联文档）与目录（`.github/CONTRIBUTING.md:223-240`）；文档信息表的「文档状态」沿用既有标注（如「基线已确认」），交付状态取「已交付 / 规划稿 / 设计期参考 / 社区指南 / 执行约定」；示例与命令标注可用里程碑与验证方式，不得把未实现能力写成已可用（`.github/CONTRIBUTING.md:226`）。版本展示 `V<MAJOR.MINOR.PATCH>· build <yymmddhhmm>`，根 `VERSION` 为唯一来源，build 号仅展示层；CHANGELOG 遵循 Keep a Changelog 并同步版本号；社区健康文件统一放 `.github/`（**禁止创建 `.github/readme.md`**）；长期产物写 `/reports/`、`/coverage/`，会话级临时文件只放 `.tmp/` 且不入库。

#### B. 工程目录结构（当前工作树已落码 99 个工程文件；`docs/ARCHITECTURE.md:301-386,1594-1617`、`docs/QA-PLAN.md:308-328`）

```text
rust-uninstaller/
├─ .cargo/config.toml                  # msvc +crt-static
├─ Cargo.toml / Cargo.lock             # [workspace] 3 members + driver exclude
├─ rust-toolchain.toml                 # channel = "1.99"（D2）, rustfmt/clippy/rust-src, x86_64/i686 msvc
├─ deny.toml                           # GATE-06 许可证与公告策略（白名单含 OFL-1.1、Ubuntu-font-1.0）
├─ LICENSE                             # Apache-2.0（D4，T03 已落盘）
├─ resources/app.manifest              # requireAdministrator（安装版，默认 feature）
├─ resources/app.portable.manifest     # asInvoker（便携版）
├─ assets/app.ico                      # 自研 clean-room 图标（16/32/48 BMP + 256 PNG）
├─ crates/
│  ├─ uninstaller-core/                # 纯逻辑、零 Win32；Cargo.toml + src/ 65 个源文件（types/errors/i18n/config/policy/search/db/provider/scan）
│  ├─ uninstaller-platform/            # Cargo.toml + src/ 20 个源文件（三视图卸载键/MSI/Store/图标/能力探测/L2 契约测试/apps_cache SQLite 端，T09 补全）
│  └─ uninstaller-app/                 # Cargo.toml + build.rs + src/main.rs（eframe 最小骨架）
├─ docs/                               # 16 份文档（12 份核心基线 + PROJECT-KICKOFF/TASKS/STATE/IMPLEMENTATION-SPEC）
└─ .tmp/                               # 会话级临时，不入库
```

**尚未创建（规划）**：`crates/uninstaller-app/src/{ui,state}/`（T12~T14）、`crates/uninstaller-driver/`（P3，`[workspace]` exclude）、`installer/installer.iss`（M5 的 T21，D12）、`tests/fixtures/`（见下）。逐文件到三级目录的 122 文件完整树见 `README.md`「仓库结构」。

**必须补建的测试与自动化产物（M1 前 P0 解阻）**：`tests/fixtures/golden` 三份修正后的 `manifest.json`；`bench/seed_1k.ps1`、`seed_10k.ps1`、`verify_dataset.ps1`、`cleanup.ps1`；ENV-01~16 provisioning 与快照/回滚/指纹脚本；L4 自动化驱动与黄金清单比对脚本；性能埋点字段契约与采集脚本；40 条用例的构造配方脚本与夹具。

### 8.3 两档工程交付完成度

#### A. M1 可交付（v0.2.0，首个可运行工程交付）

| 维度 | 完成度判据（证据） |
| --- | --- |
| 工程与配置 | 建立 `[workspace]`（3 成员 crate + `uninstaller-driver` exclude）、`rust-toolchain.toml`、`.cargo/config.toml`、`deny.toml`、`build.rs`（VERSION 单一来源、build 号 `yymmddhhmm`、二选一 manifest 嵌入）、`eframe 0.38` 禁用默认特性启用 `glow`（`docs/ARCHITECTURE.md:1405-1417,1419-1459,1490-1517`）；**准入改为 P0 解阻闭环 + core crate 骨架就位，不再是「空工程 GATE-01~06 跑通」** |
| 功能范围 | 四类分组扫描/去重/大小估算/图标缓存、即时模糊搜索与排序记忆、详情与四项跳转、UAC 权限框架、简中文案基线、egui 骨架、配置存储与相对路径接口（`docs/ROADMAP.md:125-126,108,111`） |
| 测试与门禁 | GATE-01~08 真实执行（GATE-04 core ≥80% 阻断生效；GATE-05 趋势不阻断；降级须 PR 说明并回写）；B1~B4 构建通过、B5 反向用例失败、B6 版本一致；AC-01-1~4、AC-02-1~4、AC-03-1~3、AC-13-1~3 全通过；33 语义 id 常量表 `ui/ids.rs` 就位；`egui_kittest` 用例非阻断执行（`docs/QA-PLAN.md:112,821,197,667`） |
| 环境与基线产物 | fixtures 库与三份修正后的黄金清单；1k/10k 基准数据集与 4 个 seed 脚本；ENV-01~16 快照/回滚 SOP；§6.18 性能基线报告（首次无缓存 ≤8s 实测值入报告）；§6.19 首轮冒烟与降级项登记 |
| 明确不属于 M1 | 卸载向导/残留清理/强制卸载/批量/导出/启动项/ETW/多语言切换/便携包/签名发布（`LICENSE` **已随 M1 以 Apache-2.0 落盘**，T03/D4；代码签名属 GA 前，Q-06）（`docs/ROADMAP.md:135-186`） |

#### B. M6 GA 可交付（v1.0.0，正式发布）

| 维度 | 完成度判据（证据） |
| --- | --- |
| 功能范围 | 全部 P0 Must 与 GA 范围内 P1/P2 交付项（FR-01~FR-14），P3 内核 minifilter 驱动**不随 GA 分发**并给出决策结论（`docs/ROADMAP.md:180,206-211`） |
| 验收与回归 | 184 条用例全量回归、56 条 AC 100% 通过、SAFE 全量重跑且受保护项指纹零变化、COMPAT 全量、性能与 M1 基线劣化 ≤15%、首次无缓存 ≤8s 入报告；无 S1/S2 未关闭；core ≥80% 只升不降，M6 决定 platform 是否升级阻断（`docs/QA-PLAN.md:826,840,211`） |
| 质量与风险 | NFR-01~08 全达标；GA 门槛风险已缓解或有经批准应急预案；遗留缺陷均为 S3/S4 且有产品经理签署处置结论、无「已知问题」落在 P0 AC 上（`docs/ROADMAP.md:182-184`、`docs/QA-PLAN.md:844`） |
| 合规与发布产物 | B1~B6 四构件 exe + sha256 + SBOM + `Cargo.lock` 归档；签名验签、Defender 无告警、SmartScreen 已知发布者或登记 R-10 残余风险、30 分钟抓包零出站、clean-room 复核；`LICENSE` 发布并同步 README/CHANGELOG；版本展示五处一致（`VERSION`、README 徽章与页脚、`CHANGELOG.md`、应用内 `app-version-footer`、日志头部；`docs/QA-PLAN.md:843`） |

### 8.4 逐项验收清单（可勾选 Done 判据）

#### A. 本规格书 Done
- [x] §0~§8 齐备，全部结论带 `文件:行号` 证据；不粉饰「全绿」
- [x] 数字与仓库一致；相对周数/人月标注「规划估算假设、非承诺日期」
- [x] Q-11 已由用户裁决为方案 A（D5）并回写；B-01~B-10、N-01~N-07 完整披露，解阻状态见 §7.2/§7.4（T04/T06 已闭环）
- [x] 无 `TODO`/`TBD`/空表格；README 索引与 CHANGELOG 已同步

#### B. M1 开工前 P0 解阻 Done
- [x] Q-11 与便携零注册表例外、AC-05-2、Q-04/06/07/08 已裁决（D5~D8）并回写 PRD/ARCH/CLI/UI/RISKS/QA
- [ ] E-04~E-06、E-10~E-12 闭环：E-10~E-12 的裁定已由 T06 落地（`DbSink` 与可编译 trait、`source_fingerprint` 列、`SafePath` 分层、core 零 `rusqlite` 与版本注入）；E-04~E-06 的工程落地（三 crate 清单、`resources/`、DDL 迁移实测）归 T07/T08/T10（T07/T08 代码已落盘，DDL 迁移与扫描实测归 T09/T10）
- [x] QG-01~08 门禁位置修正；GATE-09 4 处悬空引用已清除并确立「不设 `GATE-09`」口径；L1→GATE-03、L5 独立性能门禁（非 PR 阻断）已标注（T04 完成）
- [ ] ENV-01~16 搭建脚本/快照 SOP/指纹采集脚本落地；「14 格 vs 16 环境」口径统一
- [ ] 性能埋点字段（`startup.first_frame_ms`、`scan.phase_a_ms`、`scan.phase_b_ms` 等）在 DATA-MODEL 与 ARCH 定义并与 `QA-PLAN.md:356` 对齐
- [ ] 黄金清单串包拆分；40/184 用例补齐构造配方；L4 自动化驱动与比对脚本可用
- [ ] M1 准入条款改写，消除「空工程 GATE-01~06 跑通」与 core ≥80% 阻断冲突

#### C. M1 可交付 Done
- [ ] 工作区/工具链/构建配置/VERSION 单一来源已就位（T01/T03/T07 代码完成，`docs/TASKS.md:55-57,76`）；B1~B4 链接、B6 一致断言与 B5 反向用例待 Windows SDK 环境复跑（`docs/STATE.md` §3 第 1 条）
- [ ] GATE-01~08 真实执行且阻断项全绿（GATE-04 core ≥80% 生效；GATE-05 趋势归档；降级在 PR 说明并回写）
- [ ] FR-01/02/03/13 与 14 条 M1 AC 全通过；性能基线达标；Win7/8.1/10/11 冒烟并登记降级项
- [ ] `ui/ids.rs` 33 语义 id 就位；`egui_kittest` 查询型用例非阻断执行；fixtures 与 1k/10k 数据集就位

#### D. M6 GA 可交付 Done
- [ ] 56 条 AC 100% 通过、184 条用例全量回归、无 S1/S2 未关闭
- [ ] NFR-01~08 全达标、性能劣化 ≤15%、core ≥80% 只升不降、platform/app 趋势决定已作
- [ ] SAFE 001~014 与 COMPAT 001~008 全通过、§8.2 GA 检查清单逐项签署
- [ ] B1~B6 产物归档、签名验签、Defender/SmartScreen/零出站/clean-room 复核通过
- [ ] `LICENSE` 发布并同步 README/CHANGELOG；版本展示五处一致；GA 门槛风险缓解结论与 P3 驱动决策已记录

---

## 9. 权威口径与阅读路径

| 主题 | 权威来源 |
| --- | --- |
| 启动规格与开工前置 | `docs/PROJECT-KICKOFF.md`（本文件，汇编自产品/架构/QA 三维度审查） |
| 需求与验收标准 | `docs/PRD.md` |
| 优先级与迭代节奏 | `docs/ROADMAP.md` |
| 风险登记 | `docs/RISKS.md` |
| 架构与 Win32 映射 | `docs/ARCHITECTURE.md` |
| 类型、DDL 与导出格式 | `docs/DATA-MODEL.md` |
| 界面与语义 id | `docs/UI-UX-SPEC.md` |
| 测试与质量门禁 | `docs/QA-PLAN.md` |
| 使用者与贡献者说明 | `docs/USER-GUIDE.md`、`docs/FAQ.md`、`.github/CONTRIBUTING.md` |
| 实施上下文（技术栈、目录、接口、验收与顺序） | `docs/IMPLEMENTATION-SPEC.md`（§0~§5 产品侧 + §6~§10 技术侧） |

建议阅读顺序：本项目启动先看本文件 → `docs/PRD.md` → `docs/ROADMAP.md` → `docs/ARCHITECTURE.md` §15 → `docs/QA-PLAN.md` §3；跨文档冲突按 PRD §8「冲突处理约定」同轮同步，不得分叉。
