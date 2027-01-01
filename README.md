# rust-uninstaller

![version](https://img.shields.io/badge/version-V0.1.0%C2%B7%20build%202612301639-blue?style=flat-square)
![platform](https://img.shields.io/badge/platform-Windows%207%20%7C%208%20%7C%208.1%20%7C%2010%20%7C%2011-informational?style=flat-square)
![tech](https://img.shields.io/badge/Rust%20%2B%20egui%2Feframe-native-orange?style=flat-square)
![status](https://img.shields.io/badge/status-M1%20in%20progress-yellow?style=flat-square)

**Windows 桌面端专业卸载与系统清理工具**，使用纯 Rust 原生 GUI（egui/eframe）实现。统一呈现桌面应用、系统组件、隐藏项与 Microsoft Store 应用，提供卸载向导、残留文件与注册表清理、强制卸载、批量操作、启动项管理与安装追踪，并以风险分级、二次确认与完整日志保证过程可控、可审计。

> 当前版本 `0.1.0` 为**M0 文档基线 + M1 工程落码**：文档体系（`docs/` 16 份 + 根配置）已交付；Rust 三 crate 工作区、`crates/uninstaller-core` 规则基座/扫描/搜索排序视图链路、platform 三视图数据源/图标/平台跳转/能力探测/`GL_VERSION` 解析、app 的 egui 列表界面（菜单栏、工具栏、筛选栏、四列表头与虚拟滚动列表、详情面板与四项跳转、分组切换与页脚）、简中文案 i18n 基线与 OpenGL < 2.0 独立错误界面已落盘（T01~T03、T09、T12~T15 完成，T07/T08/T10 代码完成但覆盖率、SQLite 与 MSVC 判据受本机环境阻塞，见 [`docs/STATE.md`](docs/STATE.md)）；M1 余下的是 Win7/RDP 真机记录与出口门禁（T15 环境判据、T16）。功能行为以发布版本为准。

---

## 核心特性一览

| 能力 | 说明 | 优先级 | 计划里程碑 |
| --- | --- | --- | --- |
| 应用列表与扫描 | 四类分组（Apps / System / Hidden / Microsoft Store Apps），注册表卸载键、Windows Installer、Appx/MSIX 数据源，大小估算与图标缓存，F5 全量与增量刷新 | P0 | M1 / v0.2.0 |
| 搜索与排序 | 即时模糊匹配、Esc 清空、按名称/大小/安装日期排序并记忆 | P0 | M1 / v0.2.0 |
| 软件信息与跳转 | 版本、发布者、安装路径、日期、官网；Ctrl+R 注册表、Ctrl+E 目录、Ctrl+W 官网、Ctrl+G 搜索 | P0 | M1 / v0.2.0 |
| 权限与 UAC | 安装版 `requireAdministrator`（用户拒绝 UAC 时 Windows 不创建进程）；便携版 `asInvoker` 且零系统写入（需管理员权限的动作禁用并提示改用标准安装版）；asInvoker 形态（便携版、非管理员组、策略禁止提权）只读降级、只读能力完整可用 | P0 | M1 / v0.2.0 |
| 卸载向导 | 调用自带卸载器、超时与进程终止、残留深度扫描、复核窗口两组清单 | P0 | M2 / v0.3.0 |
| 残留清理 | 追踪数据优先 + 启发式匹配，`safe`/`caution`/`critical` 风险分级，占用检测与重启延迟删除 | P0 | M2 / v0.3.0 |
| 强制卸载 | 跳过卸载器，清理服务与驱动、文件关联、COM 组件与外壳扩展、快捷方式（删除前 unpin） | P1 | M3 / v0.4.0 |
| 批量操作 | 多选、合并残留清单复核、仅删除列表项（不动磁盘与注册表） | P1 | M3 / v0.4.0 |
| 导出与日志 | HTML 列表报告、XML 残留清单、逐次尝试与错误码的详细日志 | P1 | M3 / v0.4.0 |
| 多语言与主题 | 简体中文（默认）→ 繁体中文（台湾用语）→ 英文，回退链与枚举校验；明/暗/跟随系统 | P1 | M5 / v0.6.0 |
| 启动项管理 | Run/RunOnce 键、启动文件夹、任务计划程序启动任务（UWP 尽力探测），启停增删与来源跳转（Win8+ 用 `StartupApproved`，Win7 由本工具托管） | P1 | M4 / v0.5.0 |
| 安装追踪器 | ETW 实时追踪安装的文件与注册表改动（Win7 回退 `NT Kernel Logger`），可选用户态追踪服务，嵌套合并与追加追踪，右键/托盘/CLI 入口 | P2 | M4 / v0.5.0 |
| 便携模式 | U 盘运行，不写系统注册表与服务、不装追踪服务，配置随程序目录 | P2 | M5 / v0.6.0 |
| 命令行集成 | 五个公开参数：`/install`、`/install_log`、`/uninstall_service` 随 FR-10 在 M4 交付，`/startup`、`/store_apps` 在 M5 交付；单实例互斥与参数转发 | P2 | M4（部分）/ M5 |
| 内核 minifilter 驱动 | 追踪能力的高权限增强，需代码签名与兼容性验证 | P3 | 条件触发（不纳入 v1.0 门槛） |

完整需求与验收标准见 [`docs/PRD.md`](docs/PRD.md)。

---

## 文档索引

| 文档 | 内容 | 状态 |
| --- | --- | --- |
| [`docs/PROJECT-KICKOFF.md`](docs/PROJECT-KICKOFF.md) | 项目启动规格书：项目目标与核心范围、关键需求与验收标准、目标用户与使用场景、交付物优先级、技术约束与限制、里程碑与时间预期、探索性任务与风险、输出要求与可交付完成度 | 已交付（启动规格） |
| [`docs/PRD.md`](docs/PRD.md) | **唯一需求来源**：项目概述、目标用户、FR-01~FR-14、NFR-01~NFR-08、用户旅程、需求追踪矩阵、待确认问题、术语表 | 已交付 |
| [`docs/IMPLEMENTATION-SPEC.md`](docs/IMPLEMENTATION-SPEC.md) | 实施上下文规格书（M1 实施上下文）：产品侧 §0~§5（目标、范围、用户场景、裁决与验收口径）+ 技术侧 §6~§10（技术栈与运行环境、代码风格与目录约定、接口与异常处理、交付物与验收标准、实施顺序与依赖图） | 已交付（完整版） |
| [`docs/ROADMAP.md`](docs/ROADMAP.md) | 优先级框架（MoSCoW + RICE）、依赖图、M0~M6 迭代计划、退出条件、范围裁剪策略 | 已交付 |
| [`docs/RISKS.md`](docs/RISKS.md) | 风险登记册 R-01~R-13：概率/影响/等级、触发信号、缓解与应急预案、责任人、风险矩阵 | 已交付 |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | 系统架构、模块划分、平台抽象接口、服务/延迟删除/追踪/启动项能力与关键技术方案（含 §14 技术复核 F-01~F-09） | 已交付 |
| [`docs/DATA-MODEL.md`](docs/DATA-MODEL.md) | 数据模型：应用条目与去重键、残留项、追踪会话、启动项、配置与延迟删除队列 | 已交付 |
| [`docs/UI-UX-SPEC.md`](docs/UI-UX-SPEC.md) | 界面与交互规范：布局、语义化 kebab-case id 清单、快捷键、确认分级、状态与错误文案 | 已交付 |
| [`docs/QA-PLAN.md`](docs/QA-PLAN.md) | 测试策略与质量门禁、用例（184 条）、NFR 验证方案（含阶段 A/B 计时口径）、里程碑回退门禁与需求-测试追踪矩阵 | 已交付（QA） |
| [`docs/USER-GUIDE.md`](docs/USER-GUIDE.md) | 面向最终用户与 IT 管理员：系统要求与 Win7 差异、安装与配置（安装版/便携版、数据位置、`config.json` 字段与默认值）、使用指南（界面元素 id 对照）、数据隐私与脱敏、故障排查速查表 | 已交付（规划稿） |
| [`docs/FAQ.md`](docs/FAQ.md) | 常见问题 27 条（权限、卸载与残留、强制卸载与批量、安装追踪、启动项、便携与介质、平台兼容、数据隐私与恢复、反馈、联网与安装），每条给结论、依据与操作 | 已交付（规划稿） |
| [`docs/CLI-REFERENCE.md`](docs/CLI-REFERENCE.md) | 命令行参考：调用约定、5 个公开参数的语法与退出码语义（0 成功 / 非 0 失败；数值映射由 M4 固化）、内部参数（非用户接口）、平台与运行模式差异、安全与审计 | 已交付（设计期参考） |
| [`docs/API-REFERENCE.md`](docs/API-REFERENCE.md) | 接口参考（设计期）：crate 公开面、核心数据契约、trait 与服务接口、事件与状态机、错误码、API 稳定性政策 | 已交付（设计期参考） |
| [`docs/EXAMPLES.md`](docs/EXAMPLES.md) | 示例集：配置、便携布局、命令行、管理员场景、数据格式与安全反例 | 已交付（设计期参考） |
| [`docs/TASKS.md`](docs/TASKS.md) | 唯一任务清单：M0~M6 任务（M1 细粒度 T01~T16、M2~M6 粗粒度 T18~T22）、已完成区（T17「M0 收口」、T23「文档体系与一致性更新」、T05、T04、T06、T01~T03）、受阻任务 T07/T08 的卡点、可核对验收判据与待裁决登记 D1~D12 | 已交付（执行约定） |
| [`docs/STATE.md`](docs/STATE.md) | 项目状态：当前里程碑与阶段、本轮进展、已知坑、下一步与裁决状态（只保留最近一轮） | 已交付（执行约定） |
| [`PROMPT.md`](PROMPT.md) | 项目接力执行指令：每轮循环、验收命令 V1~V5、停止条件与输出格式（由主理人维护、执行者只读，非产品文档） | 已交付（执行约定） |
| [`.github/CONTRIBUTING.md`](.github/CONTRIBUTING.md) | 贡献指南：开发环境、分支与提交规范、评审流程，以及缺陷与功能请求的反馈方式 | 已交付（社区指南） |
| [`CHANGELOG.md`](CHANGELOG.md) | 版本变更记录（随版本号同步；`[0.1.0]` 为文档基线，`[Unreleased]` 记 M1 首批落码与文档收尾） | 已交付（根配置） |
| [`VERSION`](VERSION) | 版本唯一来源（当前为 `0.1.0`，与 README 徽章/页脚、CHANGELOG 一致） | 已交付（根配置） |
| [`.gitignore`](.gitignore) | 忽略规则：构建产物 `/target/`、会话级临时目录 `.tmp/`、测试与审计报告产物 `/reports/` `/coverage/`、日志与本机 OS 产物、`build.rs` 生成的 `/resources/app.rc` | 已交付（根配置） |

> 上表列出全部约定文档与根配置，均已交付（`docs/` 下 16 份文档 + 仓库根配置与 `.github/CONTRIBUTING.md`，接力执行指令 `PROMPT.md` 亦已入索引）；当前工作树共 **159 个文件**（全仓库 Markdown 20 份 = `docs/` 16 份 + 本 README + `CHANGELOG.md` + `.github/CONTRIBUTING.md` + `PROMPT.md`；文档侧 21 + 工程侧 138，口径为 `git ls-files --cached --others --exclude-standard` 实测），Rust 工程文件 123 个，布局见下文「仓库结构」。追踪矩阵中的下游文档路径已按 `docs/PRD.md` 第 8 节 Q-03 裁定统一为 `docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/QA-PLAN.md`，命名变更时须同步矩阵与本索引。

状态口径：**已交付**＝该文档已定稿并纳入版本控制；**规划稿**＝依据当前需求与设计文档写成的面向使用者说明，功能随 M1~M6 落地（文中所述行为以发布版本为准）；**设计期参考**＝面向实现与评审的技术参考，不含可执行代码；**社区指南**＝贡献流程与反馈规范；**执行约定**＝接力执行流程文件（任务清单与项目状态），不参与产品文档验收口径。

---

## 按角色阅读路径

| 角色 | 建议阅读顺序 | 说明 |
| --- | --- | --- |
| 最终用户 | `docs/USER-GUIDE.md` → `docs/FAQ.md` → `docs/PRD.md` §1~§2（了解范围） | 先看怎么装、怎么用、出问题怎么办；关心「会不会误删」直接看 FAQ 第 B、H 组，「会不会联网或上传」看第 J 组 |
| IT 管理员 | `docs/USER-GUIDE.md` §2（安装/便携/数据位置）→ §4（隐私与备份）→ `docs/CLI-REFERENCE.md` → `docs/EXAMPLES.md` → `docs/RISKS.md` | 关注静默部署形态、配置基线（`config.json`）与脚本化调用；便携模式不写注册表是主要卖点 |
| 新贡献者 | `docs/PROJECT-KICKOFF.md` → `README.md` → `.github/CONTRIBUTING.md` → `docs/ARCHITECTURE.md` §1~§4（架构与文件清单）→ `docs/QA-PLAN.md` §2~§3（测试与门禁）→ `docs/EXAMPLES.md` | 先看启动规格与边界，再按 `docs/ARCHITECTURE.md` §4.2 的文件清单和 `docs/EXAMPLES.md` 的贡献者命令上手 |
| 架构 / 技术评审 | `docs/PROJECT-KICKOFF.md` → `docs/PRD.md` → `docs/ARCHITECTURE.md`（含 §14 技术复核、§15 实施基线）→ `docs/DATA-MODEL.md` → `docs/UI-UX-SPEC.md` → `docs/RISKS.md` | 需求以 PRD 为唯一来源；技术口径以 ARCHITECTURE / DATA-MODEL 为准；两者不一致时按 PRD §8「冲突处理约定」同轮同步 |
| QA | `docs/QA-PLAN.md` §6（用例）→ §8（门禁与 GA 检查）→ §9（需求-测试追踪矩阵）→ `docs/PRD.md` §4~§5（AC 与 NFR）→ `docs/UI-UX-SPEC.md` §12（界面验收清单） | 用例编号、章节与 NFR/风险 ID 一一对应；`docs/QA-PLAN.md` §9.3 可回溯到 `docs/RISKS.md` |

> 跨文档索引：需求的唯一来源是 `docs/PRD.md`；界面元素 id 只以 `docs/UI-UX-SPEC.md` §10 为准；`config.json` 字段与默认值只以 `docs/DATA-MODEL.md` §2.9 / §6.2 为准；里程碑与交付节奏只以 `docs/ROADMAP.md` 为准。

---

## 文档体系：覆盖范围、读者与写作约定

本节给出文档地图、读者分层与写作口径；完整规范见 [`.github/CONTRIBUTING.md`](.github/CONTRIBUTING.md) §10。

### 覆盖范围

| 主题域 | 权威文档 | 内容要点 | 主要读者 | 详略程度 |
| --- | --- | --- | --- | --- |
| 项目概述与定位 | `README.md`、`docs/PROJECT-KICKOFF.md` §0~§1、`docs/PRD.md` §1~§2 | 产品定位、目标用户、范围边界与明确不做的事 | 全部读者 | 概览（1~2 屏） |
| 安装与运行说明 | `README.md`「构建与运行前置条件」、`docs/USER-GUIDE.md` §1~§2、`docs/FAQ.md` G / J 组 | 系统要求与 Win7 差异、安装版/便携版部署、数据位置、联网与权限口径 | 最终用户、IT 管理员 | 操作步骤（可照做） |
| 功能特性与需求 | `docs/PRD.md`（FR-01~FR-14、NFR-01~NFR-08、56 条 AC） | **唯一需求来源**：功能需求、非功能需求、验收标准、追踪矩阵、术语表 | 全部读者（评审必读） | 规范（逐条可验收） |
| 配置选项 | `docs/DATA-MODEL.md` §2.9 / §6.2（唯一权威）、`docs/USER-GUIDE.md` §2.4、`docs/EXAMPLES.md` §1 | `config.json` 字段、类型、默认值与校验规则 | IT 管理员、实现者、文档作者 | 参考规范（逐字段） |
| 使用示例 | `docs/EXAMPLES.md` | 配置、便携布局、命令行、管理员场景、数据格式与安全反例 | IT 管理员、贡献者、QA | 示例（可复制并标注里程碑） |
| 命令行与 API 参考 | `docs/CLI-REFERENCE.md`、`docs/API-REFERENCE.md` | 5 个公开参数与退出码语义；crate 公开面、数据契约、trait、错误码与稳定性政策 | IT 管理员、实现者、架构评审 | 参考规范（唯一定义处） |
| 架构与数据模型 | `docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md` | 模块划分与边界、平台抽象、子系统方案、数据实体与去重/分级规则 | 实现者、架构评审、QA | 参考规范（实现依据） |
| 实施上下文 | `docs/IMPLEMENTATION-SPEC.md` | M1 实施上下文：技术栈与运行环境（MSRV 1.99、依赖、本机实测约束）、目录与代码规范、接口与异常处理、阶段交付物与验收判据、任务依赖图与裁决状态 | 实现者、架构评审、QA、主理人 | 参考规范（实施期唯一入口） |
| 界面与交互规范 | `docs/UI-UX-SPEC.md` | 布局、语义化 `kebab-case` id、快捷键、确认分级、状态与错误文案 | 实现者（app/UI）、QA | 参考规范（逐元素） |
| 测试与质量保证 | `docs/QA-PLAN.md` | 测试策略、质量门禁 GATE、184 条用例、NFR 验证口径、需求-测试追踪矩阵 | QA、实现者、发布负责人 | 规范 + 用例清单 |
| 常见问题 | `docs/FAQ.md` | 27 条问答：结论、依据、操作，按 A~J 分组 | 最终用户、IT 管理员 | 问答（结论先行） |
| 路线图、风险与交付标准 | `docs/ROADMAP.md`、`docs/RISKS.md`、`docs/PROJECT-KICKOFF.md` | M0~M6 迭代与退出条件、R-01~R-13 风险与缓解、交付物优先级与完成度判据 | 架构评审、项目经理/主理人 | 计划（里程碑粒度） |
| 贡献与变更记录 | `.github/CONTRIBUTING.md`、`CHANGELOG.md`、`VERSION` | 开发与构建门禁、提交与评审流程、写作规范；版本唯一来源与变更记账 | 新贡献者与维护者 | 流程约定（可执行） |
| 任务与项目状态 | `docs/TASKS.md`、`docs/STATE.md`、`PROMPT.md` | 唯一任务清单与验收判据、最近一轮状态、接力执行指令与停止条件 | 执行者、主理人 | 执行记录（逐轮更新） |

> 判据：同一事实若出现在多份文档中，以本表「权威文档」列所指的一份为准，其余文档只引用不复述；「内容要点」列仅用于定位，不构成规范。

### 目标读者与详略

四类读者共用同一套文档，但入口与详略不同：**最终用户**从 `README.md` 与 `docs/USER-GUIDE.md`、`docs/FAQ.md` 入手，只读概念概览与操作步骤，不进入实现细节；**IT 管理员**在操作步骤之上追加 `docs/CLI-REFERENCE.md`、`docs/EXAMPLES.md`，需要可直接使用的配置与命令行参考；**新贡献者与维护者**从 `.github/CONTRIBUTING.md` 与 `docs/ARCHITECTURE.md` 入手，使用参考规范与执行约定；**架构评审与 QA** 以 `docs/PRD.md` 为需求基线、以 `docs/ARCHITECTURE.md` / `docs/DATA-MODEL.md` / `docs/QA-PLAN.md` 为技术与质量基线，阅读执行记录与门禁。

文档整体按四层组织并保持单向精化：**概念概览**（README、PROJECT-KICKOFF、PRD §1~§2）→ **操作步骤**（USER-GUIDE、FAQ、EXAMPLES）→ **参考规范**（PRD 全文、ARCHITECTURE、DATA-MODEL、UI-UX-SPEC、CLI-REFERENCE、API-REFERENCE、QA-PLAN）→ **执行记录**（TASKS、STATE、CHANGELOG、PROMPT）。同一事实只在最权威的一份文档写全，其余文档引用而不复述。

各角色的具体阅读顺序见上文「按角色阅读路径」表，此处不重复。

### 写作约定（摘要）

完整规则见 [`.github/CONTRIBUTING.md`](.github/CONTRIBUTING.md) §10，以下为对外摘要：

- **语言**：全部文档用简体中文；繁体中文词条用台湾用语（設定 / 搜尋 / 檔案 / 複製），代码标识符、参数名与文件名保持英文原样。
- **结构**：每份文档以「文档信息」表开头（文档路径、产品版本、版本展示 `V0.1.0· build 2612301639`、文档状态、责任人、关联文档）；H1 唯一，H2 为章、H3 为节，不得跳级；长文档（建议 >200 行）附目录且锚点与标题一致。
- **状态标签**：未实现能力必须带状态标注；本索引状态取值限于「已交付 / 规划稿 / 设计期参考 / 社区指南 / 执行约定」（各文档「文档信息」表的文档状态另用「基线已确认」表示基线转正）；示例另用 `【规划示例·Mx 后可用】` 与 `【格式示例·当前不可执行】` 标明可用性，不得把规划写成已可用。
- **编号**：只沿用既有体系（FR / NFR / AC / R / Q / T / B / N / E / GATE / TC / D），不新造平行编号；需求与验收的唯一编号来源是 `docs/PRD.md`。
- **统一术语**：产品名 `rust-uninstaller`；GUI 栈写 `egui/eframe`（不写 `egui / eframe`、`eframe/egui`）；分发形态「安装版 / 便携版」与运行模式「安装模式 / 便携模式」按语境区分、不混用；核心术语固定为卸载器、卸载向导、残留项、清理清单、复核窗口、强制卸载、启动项管理、安装追踪器、批量操作、风险分级（`safe` / `caution` / `critical`）；「回退」用于语言 / i18n 与降级链，「回滚」用于版本发布回退；第三方参考产品写作 CrystalIDEA Uninstall Tool v3.8.2。新增术语先写入 `docs/PRD.md` 术语表，再在其他文档使用。
- **示例准确性**：可复制的配置、JSON / JSONL、命令行与 PowerShell 示例必须可解析、并与权威文档逐字一致——配置以 `docs/DATA-MODEL.md` §2.9 / §6.2 为准，命令行以 `docs/CLI-REFERENCE.md` 为准；每个示例标注可用里程碑与核对方法（如「M2 起可用，对照 `docs/DATA-MODEL.md` §2.9 校验字段」）。
- **更新顺序**：先改权威文档，同轮同步引用它的文档与示例；进入实现阶段后先改文档再改代码，不允许文档与实现分叉（`docs/PRD.md` §8 冲突处理约定）。
- **计数与变更记账**：文档数量等计数以当前工作树为准，改动文档集合后同步更新本 README 的文档索引与仓库结构树；每次文档变更在 `CHANGELOG.md` 的 `[Unreleased]` 小节按「文档」类目补记。

---

## 技术栈与技术前提

- **语言**：Rust（稳定版工具链），全栈 Rust。
- **GUI**：egui/eframe 原生立即模式界面，**不使用 WebView 或前端运行时**。
- **平台**：仅 Windows —— Windows 11 / 10 / 8.1 / 8 / 7（x86、x64），Windows 11 ARM64 通过 x64 模拟运行。**明确不支持 macOS、Linux、Windows XP 与 Vista**。
- **分发形态**：安装版（含可选追踪服务与资源管理器右键入口）与便携版（不写系统注册表）。
- **平台能力前提**：注册表卸载键与 Windows Installer 产品信息、Appx/MSIX 包信息（Win8+）、ETW 事件追踪、Windows 服务与任务计划程序、UAC 提权；内核 minifilter 驱动为条件性可选能力（P3）。
- **i18n**：简体中文（默认）→ 繁体中文（台湾用语）→ 英文；繁中与英文缺失键回退简体中文。

### 版本规范

- 产品版本：`0.1.0`。
- 版本号单一来源：`VERSION`、本 README 的版本徽章与页脚、`CHANGELOG.md` 三处必须一致。**本轮（M1 首批落码）保持 `0.1.0` 不升版**，待 T16 M1 出口门禁通过时统一升 `0.2.0`，并同步 `VERSION`、本 README 徽章与页脚、`CHANGELOG.md` 版本小节、全部文档信息表与 `Cargo.toml` 的 `[workspace.package].version`（决定记录在 `docs/STATE.md` 与 `CHANGELOG.md` `[Unreleased]`）。
- 展示格式：`V0.1.0· build 2612301639`（格式 `V<MAJOR.MINOR.PATCH>· build <yymmddhhmm>`，build 编号为 `yymmddhhmm` 时间戳；本基线构建号为 `2612301639`）。
- 里程碑版本序列：v0.1.0 文档基线 → v0.2.0 M1 → v0.3.0 M2 → v0.4.0 M3 → v0.5.0 M4 → v0.6.0 M5 → v1.0.0 M6（GA）。

---

## 构建与运行前置条件

**当前状态：M1 的可运行界面已落码（`cargo build -p uninstaller-app` 可产出 debug/release 二进制），仍有判据受本机与外部环境阻塞。** `crates/uninstaller-app` 已落地 egui 列表界面（菜单栏、工具栏、筛选栏、四列表头与虚拟滚动、详情面板与四项跳转、分组切换与页脚）、简中文案 i18n 基线与 OpenGL < 2.0 的独立错误界面（T12~T15）；`crates/uninstaller-platform` 已落地三视图卸载键、MSI/Store、图标、平台跳转/提权层、ADR-010 运行时能力探测与 `GL_VERSION` 解析；`crates/uninstaller-core` 已落地规则基座、阶段 A/B 扫描、四类分组、去重合并、大小估算、搜索排序视图链路与 D7 `partial_path` 处置。本机缺 Windows SDK（`cl.exe` 不在 PATH、`kernel32.lib`/`rc.exe` 缺失）使 B1~B4 构建矩阵与 `--features sqlite` 不可执行，GATE-04/05 覆盖率缺 `profiler_builtins` 不可实测；`cargo test --workspace -- --test-threads=1` 已可通过（需把 `.tmp/dlltool` 目录放在 `PATH` 首位，不引入 `windres`）。**注意：仓库不包含 `.tmp/dlltool`**，该目录是本机构建辅助产物（`.tmp/` 已被忽略），在标准 Windows SDK 环境下不需要它。详见 [`docs/STATE.md`](docs/STATE.md) 已知坑。

构建与运行的前置条件为：

1. Rust 工具链 **1.99**（MSRV，用户裁决 D2；`rustup` 安装，含 `cargo`、`rustfmt`、`clippy`，由 `rust-toolchain.toml` 固定；`cargo` 1.99.0 已在本机实测）；
2. MSVC 生成工具（Visual Studio Build Tools，含 Windows SDK），用于链接 Windows 系统库；
3. Windows 10/11 x64 开发机（Win7/8.1 目标需在对应虚拟机中验证运行）；
4. 安装版运行时需要管理员权限（`requireAdministrator`，用户拒绝 UAC 时进程不被创建）；便携版以最小权限（`asInvoker`）运行，且不执行任何需管理员权限的写入。

现状、阻塞与下一步见 [`docs/STATE.md`](docs/STATE.md)；需求以 [`docs/PRD.md`](docs/PRD.md) 为唯一来源，交付节奏见 [`docs/ROADMAP.md`](docs/ROADMAP.md)、风险见 [`docs/RISKS.md`](docs/RISKS.md)、架构与数据模型见 [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) 与 [`docs/DATA-MODEL.md`](docs/DATA-MODEL.md)、界面见 [`docs/UI-UX-SPEC.md`](docs/UI-UX-SPEC.md)、测试与门禁见 [`docs/QA-PLAN.md`](docs/QA-PLAN.md)；面向使用者的说明见 [`docs/USER-GUIDE.md`](docs/USER-GUIDE.md) 与 [`docs/FAQ.md`](docs/FAQ.md)，面向贡献者的说明见 [`.github/CONTRIBUTING.md`](.github/CONTRIBUTING.md)。

---

## 仓库结构

```text
rust-uninstaller/                            # 当前工作树 159 个文件（docs/ 16 份、全仓库 Markdown 20 份；文档侧 21 + 工程侧 138）
├─ .cargo/config.toml                        # msvc `+crt-static`（静态 CRT，Win7 兼容）
├─ .github/CONTRIBUTING.md                   # 贡献指南（环境、门禁、提交与评审、文档规范）
├─ .gitignore                                # 忽略 /target/ /reports/ /coverage/ .tmp/ /resources/app.rc 等
├─ CHANGELOG.md                              # 版本变更记录（[0.1.0] 文档基线 + [Unreleased] M1 落码）
├─ Cargo.toml                                # [workspace] 三成员 + driver exclude、lints、依赖、profile.release
├─ Cargo.lock                                # 依赖版本锁定（随仓库入库）
├─ LICENSE                                   # Apache-2.0 全文（D4，T03）
├─ PROMPT.md                                 # 接力执行指令（非产品文档）
├─ README.md                                 # 本文件
├─ VERSION                                   # 版本唯一来源（0.1.0）
├─ deny.toml                                 # GATE-06 许可证与公告策略（白名单含 OFL-1.1、Ubuntu-font-1.0）
├─ rust-toolchain.toml                       # channel = "1.99"（D2）、rustfmt/clippy/rust-src、双 msvc target
├─ rust-uninstaller.code-workspace
├─ assets/app.ico                            # 自研最小合法 ICO（16/32/48 BMP + 256 PNG）
├─ resources/app.manifest                    # requireAdministrator（安装版，默认 feature）
├─ resources/app.portable.manifest           # asInvoker（便携版）
├─ installer/{installer.iss,RemoveService.cmd}   # 安装包脚本（按 D12 随 M5 的 T21 落地）
├─ scripts/{build-matrix.ps1,package-installer.ps1}   # B1~B6 构建矩阵与产物打包
├─ crates/
│  ├─ uninstaller-app/                       # 二进制 rust-uninstaller（egui/eframe 列表界面，T12；27 个文件/25 个源文件）
│  │  ├─ Cargo.toml                          # bin、build.rs、features manifest-installed/portable、muda = { workspace = true }
│  │  ├─ build.rs                            # VERSION 比对、build 号注入、B5 互斥、app.rc 生成
│  │  └─ src/
│  │     ├─ main.rs                          # 1100×720 窗口（最小 880×560）与 eframe 启动
│  │     ├─ app.rs                           # UiApp：装字体、能力探测、首帧扫描、App::ui 入口
│  │     ├─ version.rs                       # APP_VERSION/APP_BUILD_ID/footer_text/window_title
│  │     ├─ test_fixture.rs                  # kittest 夹具（cfg(test)）
│  │     ├─ state/{mod.rs,app_state.rs,view_cache.rs,scan_bridge.rs}   # 视图状态与真实注册表扫描桥
│  │     └─ ui/
│  │        ├─ mod.rs                        # ui 模块装配
│  │        ├─ ids.rs                        # UI-UX-SPEC §10 的 33 个语义 id（ALL / M1_IMPLEMENTED）
│  │        ├─ shell.rs                      # 主视图分区（显式 Rect + scope_builder）、菜单栏、快捷键、关于窗口
│  │        ├─ toolbar.rs                    # search-box / 分组与排序 ComboBox / 卸载·强制删除·刷新
│  │        ├─ filter_bar.rs                 # app-list-toolbar 与 filter-bar 三态、已选计数、搜索呈现耗时
│  │        ├─ list/{mod.rs,columns.rs,app_list.rs}   # 四列表头（排序/分界拖动）与 40px 行虚拟滚动绘制
│  │        ├─ widgets/{mod.rs,virtual_list.rs}       # ScrollArea.show_rows 封装
│  │        ├─ detail_panel.rs               # app-detail-panel：0/1/多选三态、app-version、app-source-key
│  │        ├─ group_switcher.rs             # 四分组带计数的 selectable_label
│  │        ├─ status_bar.rs                 # 统计 + app-version-footer
│  │        ├─ banner.rs                     # permission-banner（read_only 时）
│  │        ├─ fonts.rs                      # Deng.ttf + seguisym.ttf 字体回退
│  │        ├─ format.rs                     # 大小/日期/版本/分组标签格式化
│  │        └─ tests_ui.rs                   # 7 个 kittest 查询型用例（HARNESS_LOCK 串行化）
│  ├─ uninstaller-core/                      # 纯逻辑基座：零 Win32、零 unsafe、不依赖 rusqlite（75 个文件/74 个源文件）
│  │  ├─ Cargo.toml                          # serde/serde_json/thiserror/tracing/sha2 + test-support feature
│  │  └─ src/
│  │     ├─ lib.rs                           # 模块装配与 #![forbid(unsafe_code)]
│  │     ├─ version.rs                       # 版本展示与 build 号读取
│  │     ├─ config/{mod.rs,tests.rs}         # parse_config_json：默认值 + patch 合并、枚举校验回退
│  │     ├─ db/mod.rs                        # DbSink trait、DbRequest/DbReply、NullDbSink
│  │     ├─ errors/{codes.rs,consts.rs,mod.rs,tests.rs}   # 稳定错误码 <域>.<状态> 与 CoreError
│  │     ├─ i18n/{mod.rs,tests.rs}           # Locale/回退链/validate_language
│  │     ├─ policy/{gateway.rs,gateway_tests.rs,mod.rs,protected.rs,protected_lists.rs,risk.rs,risk_tests.rs,rule.rs,safe_tests.rs}
│  │     ├─ policy/safe/{key.rs,mod.rs,path.rs,path_rules.rs}   # SafePath / SafeRegKey 纯词法校验
│  │     ├─ provider.rs                      # §7.1 全部 trait 与记录类型
│  │     ├─ provider/{contract_tests.rs,fake.rs,fake_ops.rs,fake_query.rs,records.rs,records_ops.rs,records_system.rs,tests_contract.rs}
│  │     ├─ scan/{cleanup.rs,convert.rs,convert_date.rs,dedup.rs,dedup_merge.rs,group.rs,mod.rs,pipeline.rs,size.rs,tests.rs,tests_d7.rs,tests_group.rs,tests_perf.rs}
│  │     ├─ search/                          # 16 个文件：dedup/normalize/fuzzy/filter/mod、query(截断归一)、sort(四字段×双方向)、view+view_rows(ListView)、
│  │     │                                    #   testkit 与 tests{,_filter,_query,_sort,_view,_perf_view}
│  │     └─ types/{app.rs,cleanup.rs,config.rs,config_sections.rs,config_view.rs,error_kind.rs,group.rs,mod.rs,pending.rs,service.rs,trace.rs,trace_enums.rs}
│  └─ uninstaller-platform/                  # 唯一允许调用 Win32 的 crate（21 个文件/20 个源文件）
│     ├─ Cargo.toml                          # core/windows/windows-core/windows-future/winreg/rusqlite(optional)/image/tracing + sqlite、test-support features
│     └─ src/
│        ├─ lib.rs                           # 模块装配与 WindowsProvider 入口
│        ├─ windows_impl.rs                  # WindowsProvider：AppSourceProvider/IconProvider/PlatformProvider 实现
│        ├─ capabilities.rs                  # probe_capabilities：ADR-010 十二项运行时探测汇总
│        ├─ capabilities/probe.rs            # 十项 Win32 单项探测（含 RmStartSession 会话键固定 33 缓冲）
│        ├─ contract_tests.rs                # L2 契约测试（WindowsProvider 复用 core 共享断言）
│        ├─ tests.rs                         # platform 纯逻辑单测
│        ├─ appx/mod.rs                      # Store 包枚举（StoreScanOutcome 降级语义）
│        ├─ db/{error.rs,mod.rs,schema.rs}   # apps_cache SQLite 端（feature sqlite，B-04）
│        ├─ icons/{gdi.rs,mod.rs}            # IconProvider：HICON→RGBA8、PNG/ICO 缓存
│        ├─ registry/{fields.rs,installer_products.rs,mod.rs,read.rs,tests.rs,tests_views.rs,uninstall_keys.rs}
│        └─ win/mod.rs                       # UTF-16 等 Win32 辅助
└─ docs/                                     # 共 16 份文档
   ├─ PROJECT-KICKOFF.md                     # 项目启动规格书（目标、范围、约束、里程碑与交付标准）
   ├─ IMPLEMENTATION-SPEC.md                 # 实施上下文规格书（产品侧 §0~§5 + 技术侧 §6~§10）
   ├─ PRD.md                                 # 产品需求文档（唯一需求来源）
   ├─ ROADMAP.md                             # 路线图与迭代计划
   ├─ RISKS.md                               # 风险登记册（R-01~R-13）
   ├─ ARCHITECTURE.md                        # 系统架构与技术方案
   ├─ DATA-MODEL.md                          # 数据模型
   ├─ UI-UX-SPEC.md                          # 界面与交互规范
   ├─ QA-PLAN.md                             # 测试与质量保证方案
   ├─ USER-GUIDE.md                          # 用户指南（安装、配置与使用）
   ├─ FAQ.md                                 # 常见问题
   ├─ CLI-REFERENCE.md                       # 命令行参考
   ├─ API-REFERENCE.md                       # 模块与接口参考
   ├─ EXAMPLES.md                            # 示例代码与用法示例
   ├─ TASKS.md                               # 唯一任务清单（M0~M6 任务、已完成区、待裁决登记）
   └─ STATE.md                               # 项目状态（最近一轮进展、已知坑、下一步）
```

> 上图为当前工作树的实际布局（`git ls-files --cached --others --exclude-standard` 实测 159 个文件 = 文档侧 21 + 工程侧 138；逐条与文件清单核对，0 缺失 0 虚构），目录注释即该文件职责；`crates/uninstaller-core/src/**` 共 74 个源文件（`search/` 16 个，单文件 ≤200 行）、`crates/uninstaller-platform/src/**` 20 个源文件、`crates/uninstaller-app/src/**` 25 个源文件（`ui/` 17 个、`state/` 4 个）。后续里程碑新增：`tests/fixtures/`（P0 解阻）、`crates/uninstaller-driver/`（P3，`[workspace]` exclude）；`resources/app.rc` 由 `build.rs` 生成且已忽略，不入库。项目文档统一存放于 `docs/`（16 份均已交付），贡献与反馈规范放在 `.github/CONTRIBUTING.md`，仓库根只保留约定配置与社区惯例文档。

---

## 合规与免责声明

- **独立实现（clean-room）**：本产品在功能分类与交互模式上参考了公开的第三方卸载工具设计，但**完全独立设计与实现**：不复用任何第三方的名称、商标、图标、界面美术、文案、代码、私有文件格式、激活密钥体系、配置文件或内核驱动二进制；本项目与所参考的第三方产品无任何关联、合作或授权关系。
- **操作风险**：卸载、强制删除与注册表清理会修改系统状态。产品通过风险分级、默认最小勾选、二次确认、注册表备份与详细日志降低风险，但**最终清理清单由用户复核确认**，用户应在执行前阅读复核窗口内容并保留必要备份。
- **数据与隐私**：不采集、不上传用户软件清单或使用遥测；日志与报告保存在本地，导出文件可能包含本机软件信息，请谨慎分享。
- **无担保**：本软件按「现状」提供，不附带任何明示或默示担保；因使用本软件导致的系统或数据损失，由使用者自行承担。

## 许可

本项目以 **Apache License 2.0** 发布（用户裁决 **D4**：立即以 Apache-2.0 发布，不再等待 M6）。仓库根目录的 `LICENSE`（Apache-2.0 全文，版权行 `Copyright 2026 Sut`）与根及三 crate 的 `license = "Apache-2.0"` 已随 M1 工程骨架落盘（T03，`docs/TASKS.md:57`）。第三方依赖的许可证须为 MIT / Apache-2.0 / BSD 等宽松许可并通过 `cargo deny check`（`.github/CONTRIBUTING.md` §12、`docs/ARCHITECTURE.md` §15.3；`deny.toml` 白名单已含 `OFL-1.1` 与 `Ubuntu-font-1.0`，用于 `epaint_default_fonts` 内嵌字体）。

---

<div align="right">

`V0.1.0· build 2612301639`

</div>
