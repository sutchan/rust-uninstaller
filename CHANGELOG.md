# 更新日志

本文件记录 rust-uninstaller 的全部重要变更。

格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循语义化版本（`MAJOR.MINOR.PATCH`），条目以 `type` 化动词开头（新增 / 变更 / 修正 / 移除 / 安全 / 文档 / 构建）。

版本号的唯一来源是仓库根 `VERSION`；README 版本徽章、页脚与本文件必须与其保持一致。
应用内展示格式为 `V<MAJOR.MINOR.PATCH>· build <yymmddhhmm>`（build 号为构建时间戳，不写入 `VERSION`）。

---

## [Unreleased]

### 文档

- 新增 `docs/PROJECT-KICKOFF.md`：项目启动规格书，汇编产品、架构、QA 三维度审查结论，覆盖项目目标与核心功能范围、目标用户与使用场景、关键需求与验收标准、交付物及其优先级、技术约束与限制条件、阶段划分与里程碑时间预期、探索性任务与风险点、输出要求与可交付完成度；如实列出 M1 开工前的 P0 阻塞 B-01~B-10、新发现技术矛盾 N-01~N-07 与待裁决项（Q-11 权限模型两案并列、便携零注册表例外、partial_path 处置、超时默认动作、Q-04/06/07/08）。产品版本 `0.1.0` 与 build `2612301639` 不变，属 M0 文档基线内补记。
- 同步 `README.md` 文档索引与按角色阅读路径（新增 `docs/PROJECT-KICKOFF.md`，`docs/` 文档数由 12 份更新为 13 份）。
- 新增 `docs/TASKS.md`（执行约定，唯一任务清单）：按用户裁决 D1=B 生成 M0~M6 任务清单——M1 开工解阻 T01~T06、M1 工程落地 T07~T16、M2~M6 粗粒度 T18~T22，已完成区归档 T17「M0 收口」；每条给出对应需求/门禁编号（`FR`/`NFR`/`AC`/`R`/`E`/`B`/`N`/`GATE`）、可核对验收判据、前置依赖与状态，并登记待裁决事项 D1~D12（D1=B 与 D9 已裁决，D2~D8、D10~D12 待拍板）。
- 新增 `docs/STATE.md`（执行约定，项目状态）：当前里程碑 M0 与阶段、本轮进展（`PROMPT.md` §7.1 的 V1~V5 基线实测结论）、已知坑 10 条（无 Cargo 工程致门禁命令不可执行、Rust 1.95 与本机 1.99 冲突、门禁 cargo 子命令缺失、缺 `i686-pc-windows-msvc` 目标、`LICENSE` 未发布、文档基线数值漂移、`PROMPT.md` 未入索引、QA 门禁编号悬空、外部测试环境未验证、占位符巡查判据需人工）、下一步与待裁决摘要。
- 同步 `README.md` 文档索引与仓库结构（新增 `docs/TASKS.md`、`docs/STATE.md` 两行，`docs/` 文档数由 13 份更新为 15 份，并补「执行约定」状态口径说明）。
- 本轮不改动 `PROMPT.md`、`docs/PROJECT-KICKOFF.md`、`VERSION` 与 README 版本徽章/页脚（用户裁决 D9：基线漂移只记入 `docs/STATE.md`「已知坑」；M0 期版本号与 build 号由主理人统一，不逐次升 patch，`.github/CONTRIBUTING.md:205`）。产品版本 `0.1.0` 与 build `2612301639` 不变，属 M0 文档基线内补记。
- 文档体系更新（结构、术语与一致性）：`README.md` 新增「文档体系：覆盖范围、读者与写作约定」一章（13 个主题域的权威文档 / 内容要点 / 主要读者 / 详略程度对照表，四类读者与四层详略，写作约定摘要），文档索引与仓库结构树补入 `PROMPT.md`（D10 裁决：纳入索引），技术描述统一写作 `egui/eframe`；`.github/CONTRIBUTING.md` §10 文档贡献规范补全文件名清单（增 `docs/PROJECT-KICKOFF.md`、`docs/TASKS.md`、`docs/STATE.md` 与 `PROMPT.md` 说明）并增补章节层次、示例准确性、统一术语写法、文档计数事实等条目，文档版本升为 v0.1.0（修订 2）；`docs/TASKS.md` 完成区新增 T23，D10 记为已裁决；`docs/STATE.md` 已知坑第 6、7 条与引用行号同步更新。
- 文档计数与引用对齐：`docs/PROJECT-KICKOFF.md` 文档信息表表头统一为「文档信息」并补版本展示与 `docs/TASKS.md`、`docs/STATE.md`、`PROMPT.md` 关联；§4.1、§6.2、§8.1、§8.2 的过期计数（12 份 `docs/`、18 个基线文件、15+1 份）修订为当前基线（`docs/` 15 份、全仓库 Markdown 19 份、`git ls-files` 22 个文件）；重编号因 `README.md`、`.github/CONTRIBUTING.md` 行数变化而失准的 `文件:行号` 引用（含 `CHANGELOG.md`、`README.md`、`.github/CONTRIBUTING.md` 共 20 余处），并校正与新版 §10 不一致的文档状态口径。示例准确性抽检：`docs/EXAMPLES.md` §1.1 与 `docs/DATA-MODEL.md` §6.2 默认配置逐字一致，`docs/USER-GUIDE.md` §2.4 配置项表与 `docs/DATA-MODEL.md` §2.9/§6.2 一致，全部 19 个 JSON/JSONL 示例块可解析。产品版本 `0.1.0` 与 build `2612301639` 不变，属 M0 文档基线内补记。
- 需求裁决回写与实施上下文规格书：`docs/IMPLEMENTATION-SPEC.md` 补齐架构师负责的技术侧 §6~§10（技术栈与运行环境要求（MSRV 1.99、关键依赖、构建与打包工具、运行环境基线、本机实测环境与开工就绪判据）、代码风格与目录结构约定、接口/数据模型/异常处理要求、阶段交付物与验收标准、实施顺序与依赖图与裁决状态），文档信息表状态更新为「已交付（完整版）」；`docs/ARCHITECTURE.md`、`docs/API-REFERENCE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/CLI-REFERENCE.md`、`docs/QA-PLAN.md` 按用户裁决 D2（MSRV 1.99）、D4（Apache-2.0）、D5（方案 A）、D6（便携零例外、废除 `/internal:apply-op`）、D7（`partial_path` 与超时默认动作）、D8（Q-06/Q-08）与解阻项 N-01/N-02/N-05/N-07、E-11/E-12、B-05/B-10 全量同步：trait 方法统一 `Result<T, CoreError>` 与 `StoreScanOutcome`、新增 core 侧 `DbSink` 抽象（类图与调用方指向 `DbSink`，core 不依赖 `rusqlite`）、`apps_cache`/`startup_cache` 增列 `source_fingerprint TEXT NOT NULL` 且缓存写入改 `ON CONFLICT(id) DO UPDATE`、删除 `critical && locked` 的等级 3 矛盾（等级 3 仅适用 `critical && !locked`）、超时默认「暂停等待用户选择」、`partial_path` 以 `CleanupItem{selected:false}` 进入清理清单、便携零例外与 asInvoker 只读降级、M1~M5 未签名内部构建 + sha256、build 号只注入不回写 `VERSION`。
- T04 门禁编号对齐与 T06 架构解阻完成：`docs/QA-PLAN.md` 清除 4 处 `GATE-09` 悬空引用（QG-02、L2、L4、L6 改引 §3.3/§3.4/§6.19/§8.1）、明确「`GATE-01`~`GATE-08` 仅指 §3.2 的 PR 门禁，不设 `GATE-09`」、重写 QG-01~QG-08 的「门禁位置」列、默认勾选口径统一为 `safe && !locked`、改写 TC-PERM-002/004/008 与 TC-SAFE-010/011 与 ENV-15、补 D3 工具缺失降级记录要求；`docs/ARCHITECTURE.md` §1.2/§2/§6.6/§7/§8/§9/§10/§11/§12/§13/§14/§15 与 `docs/API-REFERENCE.md` §2~§8、`docs/DATA-MODEL.md` §2/§3/§4/§6、`docs/UI-UX-SPEC.md` §4.10/§5/§13、`docs/CLI-REFERENCE.md` §2~§7 同步（含 Cargo 依赖方向更正为 `platform → core`、`app → core`、`app → platform`）。
- 文档基线计数与一致性对齐：`docs/PROJECT-KICKOFF.md` 按用户裁决 D2/D4/D5/D6/D7/D8/D12 改写（开工判定改为「具备开工条件、剩余为工程落盘」，Q-11 两案并列改为方案 A，便携零例外与废除 `/internal:apply-op`，Q-04/06/07/08 与 D12 结论回写，B-01~B-08/B-10、N-01~N-05/N-07 标注已闭环）；§4.1/§6.2/§8.1/§8.2 与 `README.md`、`.github/CONTRIBUTING.md` §10 的计数同步为 `docs/` 16 份、全仓库 Markdown 20 份、`git ls-files` 22 个文件 + 新增 `docs/IMPLEMENTATION-SPEC.md` 共 23 个；重映射因本轮行数变化而失准的 `文件:行号` 引用（`docs/PROJECT-KICKOFF.md` 153 处、`docs/TASKS.md` 25 处、`docs/IMPLEMENTATION-SPEC.md` 4 处），`docs/STATE.md` 重写为本轮状态。产品版本 `0.1.0` 与 build `2612301639` 不变，属 M0 文档基线内补记。

### 待实现（尚无对应源码）

- 本轮周期尚未开始代码实现：M1（列表扫描，v0.2.0）的 Rust 工程、crate 与源码均未创建，`Cargo.toml`、`Cargo.lock`、`src/`、`tests/` 尚未存在。
- 尚未落地：`LICENSE`（用户裁决 D4：项目以 **Apache-2.0** 发布，`LICENSE` 与 `Cargo.toml` 的 `license = "Apache-2.0"` 由工程师随 M1 工程骨架落盘；裁决与文档回写已完成）。测试与质量保证方案已随本基线交付，见 `docs/QA-PLAN.md`。

---

## [0.1.0] - 2026-12-30

文档基线版本，构建号 `2612301639`（展示为 `V0.1.0· build 2612301639`）。

**本版本为纯文档基线：不含任何 Rust 源码、`Cargo.toml`、可执行产物或测试代码，文档中描述的能力均未实现。**

### 文档

- 新增 `docs/PRD.md`：产品需求文档（唯一需求来源），包含项目概述与四项边界、目标用户与用户故事、FR-01~FR-14 功能需求及验收标准、NFR-01~NFR-08 非功能性需求、用户旅程、需求追踪矩阵、待确认问题（Q-01~Q-10，含裁定状态：Q-01/Q-02/Q-03/Q-05/Q-09/Q-10 已裁定，Q-04/Q-06/Q-07/Q-08 已记录待确认，以 `docs/PRD.md` §8 为准）、术语表与参考来源。
- 新增 `docs/ROADMAP.md`：优先级框架（MoSCoW 与 RICE 评分口径）、里程碑依赖图、M0~M6 迭代计划与退出条件、里程碑汇总表、范围裁剪策略。
- 新增 `docs/RISKS.md`：风险登记册 R-01~R-13（概率 / 影响 / 等级、触发信号、缓解措施、应急预案、责任人；含新增 R-13「Win7 图形后端与托盘集成兼容性（OpenGL 版本 / RDP 会话 / 托盘创建线程）」）、风险矩阵与复核机制。
- 新增 `docs/ARCHITECTURE.md`：系统架构与技术选型，包含分层架构、模块与 crate 布局及文件清单、并发模型（UI 单线程 + 工作线程 + channel 事件流 + Job Object 进程隔离）、Windows API 与 crate 映射表、`PlatformProvider` 平台抽象接口、安全策略网关与风险分级、关键子系统设计（两阶段扫描、卸载编排状态机、重启延迟删除、ETW 安装追踪、启动项管理、配置与存储、错误分层）、关键调用时序、ADR-001~ADR-010、构建打包发布、需求追踪对照、与 PRD 的复核发现（F-01~F-09）、实现假设（A-01~A-05）与 M1 启动基线（依赖版本、crate feature 锁定与开工清单）。
- 新增 `docs/DATA-MODEL.md`：数据模型，包含核心类型与枚举（`InstalledApp`、`DedupKey`、`StartupEntry`、`CleanupItem`、`TraceSession`、`UninstallSession`、`PendingDeleteEntry`、`AppConfig`、`BatchJob`、`ExportPayload`）、分组与风险判定规则、规则 ID 表、HTML/XML/CSV 导出格式与脱敏转义规则、删除阶段固定顺序、SQLite DDL（`PRAGMA user_version = 1`）与迁移约定、`config.json` 默认值、追踪 JSONL 格式、数据生命周期与清理策略、字段级示例数据。
- 新增 `docs/UI-UX-SPEC.md`：界面与交互规范，包含信息架构与主视图、窗口布局、对话框与流程（卸载向导、强制删除、导出、延迟删除、批量、安装追踪、日志查看器、偏好设置、托盘、首次权限引导）、全局状态矩阵与二次确认阶梯、快捷键全表、视觉规范（明暗主题色板 token、字号阶梯、间距圆角、图标规范、列表密度）、多语言规范与台湾用语术语表、无障碍要求、语义化 kebab-case id 全清单、界面验收清单。
- 新增 `README.md`：项目简介、核心特性一览与计划里程碑、文档索引、技术栈与技术前提、版本规范、构建与运行前置条件、仓库结构、合规与免责声明、许可说明。
- 新增 `docs/QA-PLAN.md`：测试与质量保证方案（11 章，183 条用例），包含质量目标、测试策略与测试金字塔、质量门禁、测试环境矩阵、测试数据设计、用例编号体系与全量测试用例（覆盖 FR-01~FR-14、NFR-01~NFR-08 与 R-01~R-13 的需求-测试追踪矩阵）、缺陷管理、里程碑测试门禁与 GA 检查清单、测试报告模板与度量指标、与其他文档的一致性说明；本基线内该文档已补充目录（随 commit `85bb49a` 落库）并按最终架构门禁口径完成对齐（commit `fc68d08`）。
- 新增 `docs/USER-GUIDE.md`：用户指南（规划稿），面向最终用户与 IT 管理员，覆盖安装与首次运行、界面与配置、卸载与残留清理、启动项与安装追踪、便携模式、数据与隐私、故障排查；逐项标注适用里程碑与限制，功能随 M1~M6 落地，最终行为以发布版本为准。
- 新增 `docs/FAQ.md`：常见问题（规划稿，27 条问答，10 个分组），按 A「权限与账户」、B「卸载与残留清理」、C「强制卸载与批量操作」、D「安装追踪」、E「启动项管理」、F「便携模式与只读介质」、G「平台与兼容性」、H「数据、隐私与恢复」、I「反馈渠道」、J「联网、安装与升级」组织；每条含「简明结论」与「依据 / 操作」，依据引用 `docs/PRD.md` 的 FR/NFR/AC 编号与设计文档章节。
- 新增 `docs/EXAMPLES.md`：示例代码与用法示例（规划示例），含配置 `config.json` 完整示例与损坏恢复、便携目录布局、命令行示例、IT 管理员 PowerShell 场景、数据格式样本（安装追踪 JSONL、卸载日志条目、清理复核 XML、CSV 导出）、贡献者本地命令与常见错误/安全反例；每条示例带状态标签（`【规划示例·M1 后可用】`／`【格式示例·当前不可执行】`）与核对方式，数据样本取自 `docs/DATA-MODEL.md` §4.2/§4.3/§6.2/§6.3/§8.7/§8.8/§8.11，命令取自 `docs/ARCHITECTURE.md` §15.3/§15.4 与 `docs/QA-PLAN.md` §3。
- 新增 `.github/CONTRIBUTING.md`：贡献指南（社区指南，按社区健康文件约定置于 `.github/` 下），覆盖欢迎与适用范围（clean-room 声明）、按角色先读哪些文档、开发环境（Rust 1.95 工具链、MSVC 与 Windows SDK、不联网拉依赖）、构建与质量门禁（引自 `docs/ARCHITECTURE.md` §15.3 与 `docs/QA-PLAN.md` §3）、目录与 crate 结构、编码规范、测试要求、提交规范、PR 流程、文档贡献规范、Issue 规范、合规与许可。
- 新增 `docs/CLI-REFERENCE.md` 与 `docs/API-REFERENCE.md`（设计期参考，规划稿，由架构文档在 commit `54774b3` 同批交付）：命令行参考定义 5 个公开参数（`/startup`、`/store_apps`、`/install`、`/install_log`、`/uninstall_service`）与 2 个内部参数（`/internal:apply-op`、`/internal:pending-cleanup`）的调用约定、模式差异与安全审计要求，退出码只记录 `docs/PRD.md` 与 `docs/ARCHITECTURE.md` 已明确的语义（具体数值集合与映射在 M4 实现时固化并回写 `docs/CLI-REFERENCE.md` §1.3）；接口参考汇总分层与 crate 公开面、数据契约索引、trait 与服务接口、事件与状态机、错误码与稳定性政策，方法签名均取自已落盘章节、未新增未定义签名，且不提供外部 C ABI、网络 API 或插件 ABI。二者内容以架构文档为准，本版本不对其参数语义、退出码或接口细节作任何可执行性声明。
- 本轮新增的 `docs/USER-GUIDE.md`、`docs/FAQ.md`、`docs/EXAMPLES.md` 与 `.github/CONTRIBUTING.md` 均为规划稿／规划示例／社区指南，仅依据既有设计文档编写，**不表示对应功能已实现、命令可执行或参数已被验证**。
- 目录与基线构成：`docs/PRD.md`、`docs/ROADMAP.md`、`docs/RISKS.md`、`docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md` 与 `docs/QA-PLAN.md` 均已附带目录（章首「目录」小节）；上述设计文档连同 `docs/CLI-REFERENCE.md`、`docs/API-REFERENCE.md`、`docs/USER-GUIDE.md`、`docs/FAQ.md`、`docs/EXAMPLES.md` 与 `.github/CONTRIBUTING.md`，同属 `[0.1.0]` 文档基线的组成部分（版本 `0.1.0`、build `2612301639`）。
- 基线内补记（QA 完整性审计）：`docs/FAQ.md` 新增 J 组「联网、安装与升级」与 Q-26、Q-27（共 27 条问答、10 个分组）并修正失效锚点；`docs/USER-GUIDE.md` 补全安装、联网与退出码说明；`docs/PRD.md` FR-14 补规则 6 退出码口径；`docs/ROADMAP.md`、`README.md` 与架构、数据模型文档同步个别措辞（commit `656611e`、`7100c18`）。产品版本 `0.1.0` 与 build `2612301639` 不变，属同一文档基线内的补记，不新增版本小节。

### 新增（根目录配置）

- 新增 `VERSION`：值 `0.1.0`，作为产品版本号的唯一来源（build 号 `2612301639` 仅出现在展示层，不写入本文件）。
- 新增 `.gitignore`：忽略构建产物（`/target/`）、会话级临时目录（`.tmp/`）、测试与审计报告产物（`/reports/`、`/coverage/`、`/playwright-report/`、`/test-results/`、`audit-*.json`、`*-result.json`）、日志（`*.log`、`*.out`）、配置损坏副本（`config.corrupt.*.json`）与本机 OS 产物；并显式保留 `Cargo.lock` 与 `rust-uninstaller.code-workspace` 入库。
- 新增 `CHANGELOG.md`：本文件。

### 构建

- 未构建任何产物：仓库当前没有 `Cargo.toml`、Rust 源码或可执行文件，M0 阶段不产生构建输出。

### 安全

- 未涉及代码层面的安全修复；本版本仅建立安全相关设计基线：风险分级与默认最小勾选、内置白名单与用户排除列表、注册表删除前 `.reg` 备份、HTML/XML 导出转义、日志脱敏、clean-room 与零遥测约束（详见 `docs/ARCHITECTURE.md` §8 与 `docs/PRD.md` NFR-04、NFR-08）。

### 质量保证

- 已交付：`docs/QA-PLAN.md`（11 章，183 条用例，覆盖 FR-01~FR-14、NFR-01~NFR-08 与 R-01~R-13 追踪，M0 文档基线，commit `796ac70`；目录补充见 commit `85bb49a`，门禁口径对齐见 commit `fc68d08`）——定义质量目标、测试金字塔、质量门禁、测试环境矩阵与数据设计、用例编号体系、缺陷管理、里程碑门禁与 GA 检查清单、测试报告模板与度量指标。
- 本版本不存在可执行的自动化测试与验收记录（无源码、无可测产物）：`docs/QA-PLAN.md` 为测试方案基线，其用例将在 M1 起随源码交付逐条执行。

---

## 版本序列（规划）

| 版本 | 里程碑 | 主题 |
| --- | --- | --- |
| 0.1.0 | M0 | 文档基线（当前） |
| 0.2.0 | M1 | 列表扫描、搜索、详情、权限 |
| 0.3.0 | M2 | 卸载向导、残留清理、重启延迟删除 |
| 0.4.0 | M3 | 强制删除、批量操作、日志与导出 |
| 0.5.0 | M4 | 启动项管理、ETW 安装追踪 |
| 0.6.0 | M5 | 多语言、主题、便携模式、CLI 与打包 |
| 1.0.0 | M6 | 稳定性与 GA |

[Unreleased]: #unreleased
[0.1.0]: #010---2026-12-30
