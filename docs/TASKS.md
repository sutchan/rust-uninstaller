# 任务清单（TASKS）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/TASKS.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的唯一任务清单） |
| 责任人 | 主理人（清单范围裁决）；执行者（更新状态与验收记录） |
| 关联文档 | `PROMPT.md`、`docs/STATE.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/QA-PLAN.md`、`docs/ARCHITECTURE.md`、`docs/PROJECT-KICKOFF.md` |

## 目录

- [1. 使用规则](#1-使用规则)
- [2. 字段与状态取值](#2-字段与状态取值)
- [3. 已完成区](#3-已完成区)
- [4. 待执行区：M1 开工解阻（T01~T06）](#4-待执行区m1-开工解阻t01t06)
- [5. M1 / v0.2.0 工程落地（T07~T16）](#5-m1--v020-工程落地t07t16)
- [6. 里程碑粗粒度任务（T18~T22，M2~M6）](#6-里程碑粗粒度任务t18t22m2m6)
- [7. 待裁决事项登记（D1~D12）](#7-待裁决事项登记d1d12)
- [8. 红线](#8-红线)

---

## 1. 使用规则

- **本文件是唯一任务清单。不在此文件里的任务不做**（`PROMPT.md` §2 铁律 1）。
- 每轮从第 4~6 节取**第一条「未开始且未被阻塞」**的任务；受阻项先向上取裁决，不跳序开工。
- 新增/合并/裁剪任务**必须先获主理人确认**，不得自行扩充；范围裁剪顺序与 P0 不可裁剪约束见 `docs/ROADMAP.md` §5。
- 状态变更、完成记录与受阻原因**一律写在本文件**；每轮进展与「已知坑」写在 `docs/STATE.md`。
- 验收判据中的命令与阈值**逐字引用** `.github/CONTRIBUTING.md` §4、`docs/QA-PLAN.md` §3、`docs/ARCHITECTURE.md` §15.3~§15.4，不得自创或放宽。

## 2. 字段与状态取值

| 字段 | 含义 |
| --- | --- |
| 编号 | `T01`~`T23`，不复用、不重排 |
| 标题 | 一句话动作，可验收 |
| 对应需求 / 门禁 | 引用既有编号体系：`FR-xx`、`NFR-xx`、`AC-xx-y`、`R-xx`、`Q-xx`、`E-xx`、`B-xx`、`N-xx`、`GATE-0x`、`TC-xxx-nnn`、`Dxx`；不新造平行编号 |
| 可核对验收判据 | 一条可执行命令或一条可核对事实（含成功标准）；判据不满足即不得标记完成 |
| 前置依赖 | 未闭环则不得开工的任务编号或裁决编号 |
| 状态 | `未开始` / `进行中` / `已完成` / `受阻`（受阻须在状态格写明卡点与待裁决编号） |

---

## 3. 已完成区

| 编号 | 标题 | 完成日期 | 交付物与判据 | 依据 |
| --- | --- | --- | --- | --- |
| T17 | M0 收口（首轮初始化落盘） | 2026-12-30 | 交付物：`docs/TASKS.md`、`docs/STATE.md` 落盘，`README.md` 文档索引与仓库结构同步（`docs/` 15 份），`CHANGELOG.md` `[Unreleased]` 补记；用户裁决 D1=B（M0~M6 全量清单：M1 细粒度 T01~T16、M2~M6 粗粒度 T18~T22）、D9（不改 `PROMPT.md`，基线漂移只记入 `docs/STATE.md`「已知坑」）。判据：M0 退出条件「基线评审通过、版本号全局单一来源机制明确、无占位符」成立（本文件与 `docs/STATE.md` 写入后 `PROMPT.md` §7.1 的 V1~V5 复核通过，「无占位符」判定为仅命中条文提及，无真实占位符） | `docs/ROADMAP.md:117-121` |
| T23 | 文档体系与一致性更新（文档范围/读者/风格、术语统一、计数与引用对齐） | 2026-12-30 | 交付物：`README.md` 新增「文档体系：覆盖范围、读者与写作约定」章节并补 `PROMPT.md` 索引（D10 裁决：纳入）；`.github/CONTRIBUTING.md` §10 补齐文件名清单与章节层次、示例准确性、统一术语、文档计数事实，文档版本 v0.1.0（修订 2）；`docs/PROJECT-KICKOFF.md` 文档信息表统一、§4.1/§6.2/§8.1/§8.2 计数对齐当前基线（`docs/` 15 份、全仓库 Markdown 19 份、`git ls-files` 22 个文件）并重编号失准的 `文件:行号` 引用；`docs/STATE.md` 已知坑第 6、7 条与引用行号同步；`CHANGELOG.md` `[Unreleased]` 补记。判据：内部链接 435 条 0 失效、标题层级无跳级、19 个 JSON/JSONL 示例块可解析、`VERSION`/README 徽章与页脚/`CHANGELOG.md` 三处一致（`0.1.0` / `V0.1.0· build 2612301639`） | 用户 2026-12-30 文档更新要求；`.github/CONTRIBUTING.md` §10 |
| T05 | 需求裁决回写 `docs/PRD.md`（Q-11 等） | 2026-12-30 | 交付物：`docs/PRD.md` §8 Q-01~Q-14 全部已裁决并附裁决依据与回写目标（含 D5=D6=D7=D8 与 D2/D4 记录）；AC-13-1~3、AC-05-2（默认勾选 `safe && !locked`）、AC-04-2、AC-10-3、AC-12-1、FR-04/05/10/12/13、NFR-03/04 同步改写；`docs/USER-GUIDE.md` §2.1/§2.2/§2.5 与 §3/§5、`docs/FAQ.md` Q-01/02/04/05/08/12/13/14/22、`docs/ROADMAP.md` M1/M2/M5/M6 与汇总表同步；新建 `docs/IMPLEMENTATION-SPEC.md` 产品侧章节（§0~§5）。判据：Q-11 状态非「待确认」；AC-13-1 维持 `requireAdministrator`、AC-13-2 限定 asInvoker 只读并列出只读与写操作拦截清单；AC-12-1 零注册表/零服务/零计划任务写入差异为空；AC-05-2 写明 `safe && !locked`；便携零例外、`partial_path` 处置、卸载器超时默认动作与 Q-04/06/07/08 在 §8 各有结论；V4 占位符巡查无真实占位符 | `docs/PROJECT-KICKOFF.md:381-396`；用户裁决 D5~D8；`docs/PRD.md` §8 |
| T04 | QA 门禁编号对齐（B-08 / E-13） | 2026-12-30 | 交付物：`docs/QA-PLAN.md` §1.1 增设「门禁编号口径」并重写 QG-01~QG-08「门禁位置」列，§3.2 声明唯一可执行门禁编号（`GATE-01`~`GATE-08`），§3.3 补 Q-06 签名断言与构建矩阵现状，§2.1/§2.3/§3.4/§5.2/§6.16/§6.17/§8.1/§8.2/§11 同步；`docs/ARCHITECTURE.md` §15.3 记录 GATE 编号口径与 D3 工具降级。判据：`grep -n "GATE-09" docs/QA-PLAN.md` 的 3 处命中均为「不设 `GATE-09`」的说明句（含变更记录 1 处），无悬空引用；QG-01~QG-08 每行「门禁位置」列与其语义一致；默认勾选口径统一为 `safe && !locked`；TC-PERM-002/004/008、TC-SAFE-010/011 与 ENV-15 按 D5/D6 改写 | B-08、E-13；用户裁决 D5/D6/D7/D8；`docs/QA-PLAN.md` §1.1、§3.2、§8.1 |
| T06 | 架构解阻裁定与三文档同步（B-02/05/06/07/10、N-01~N-07） | 2026-12-30 | 交付物：`docs/ARCHITECTURE.md` §1.2/§2/§6.6/§6.7/§7.1/§7.2/§8/§8.1/§8.3/§8.4/§9.2~§9.4/§10/§11/§12/§13/§14/§15.1~§15.4/§15.7；`docs/API-REFERENCE.md` §1.3/§2/§3.1/§4/§5/§6.1/§8；`docs/DATA-MODEL.md` §2.5/§2.6/§3.4/§4.2/§6.1/§6.5/§9；另同步 `docs/CLI-REFERENCE.md` §2~§7、`docs/UI-UX-SPEC.md` §4.10/§5/§13。判据：`PlatformProvider`/`DbSink` 签名在 `docs/ARCHITECTURE.md` §7.1 与 `docs/API-REFERENCE.md` §3.1 逐字一致（`Result<T, CoreError>`、`StoreScanOutcome`、`&self`），类图中由 `DbActor` 实现 `DbSink`（`ConfigService`/`ScanService` 只指向 `DbSink`）；`apps_cache`/`startup_cache` DDL 含 `source_fingerprint TEXT NOT NULL` 且缓存写入为 `ON CONFLICT(id) DO UPDATE`；core 不依赖 `rusqlite`、build 号只注入不回写 `VERSION`；`SafePath`/`SafeRegKey` 分层与风险分级表统一到 `docs/DATA-MODEL.md` §3.3（含删除 `critical && locked` 的等级 3 矛盾，等级 3 仅适用 `critical && !locked`） | B-02/05/06/07/10、N-01~N-07、E-05/06/11/12；`docs/ARCHITECTURE.md` §7/§8/§15；`docs/API-REFERENCE.md` §3/§4 |

> 归档规则：完成项连同字段移入本区，状态区只保留未完成项；本文件不保留逐轮进度日志（进度记 `docs/STATE.md`）。

---

## 4. 待执行区：M1 开工解阻（T01~T06）

| 编号 | 标题 | 对应需求 / 门禁 | 可核对验收判据 | 前置依赖 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T01 | 工具链版本落地（D2：MSRV 1.99） | NFR-06；`.github/CONTRIBUTING.md` §3、`docs/ARCHITECTURE.md` §15.2/§15.3 | 裁决 D2 已记录：架构师已把三处 MSRV/工具链口径改为 1.99（`.github/CONTRIBUTING.md` §3、`docs/ARCHITECTURE.md` §15.2 的 `channel = "1.99"` 与 §15.3 的 `rust-version = "1.99"`、`docs/IMPLEMENTATION-SPEC.md` §6.1）；**工程师**落 `rust-toolchain.toml`（`channel = "1.99"`、双 target、`components = ["rustfmt", "clippy", "rust-src"]`）与 `Cargo.toml` 的 `rust-version = "1.99"`，并核对 `rustup show` 为 1.99（`git diff` 可查） | 无 | **受阻（D2 已裁决，待工程师落文件）** |
| T02 | 门禁工具可用性与降级书面回写（D3：先装、失败则按 §3.2 降级并回写） | GATE-04~GATE-08、R-10；`docs/QA-PLAN.md` §3.2、`docs/ARCHITECTURE.md` §15.3 | `cargo llvm-cov --version`、`cargo deny --version`、`cargo audit --version`、`cargo cyclonedx --version` 四条均返回版本号；或按 `docs/QA-PLAN.md` §3.2 降级顺序处理并书面回写 `docs/QA-PLAN.md` §3.2 与 `docs/ARCHITECTURE.md` §15.3（`git diff` 可查），**不得静默跳过**。本轮实测四条均 `error: no such command`（退出码 101）；架构师已在两处记录 D3 降级路径与本机实测（含缺 `i686-pc-windows-msvc` 与缺 Windows SDK），**工程师**执行安装或书面降级 | 无 | **受阻（D3 已裁决，待工程师执行与记录）** |
| T03 | `LICENSE` 落盘（D4：立即以 Apache-2.0 发布） | R-08；`README.md`「许可」、`docs/ROADMAP.md` M6、`docs/ARCHITECTURE.md` §15.3 | 仓库根存在 `LICENSE`（Apache-2.0）且与 `Cargo.toml` 的 `license = "Apache-2.0"` 一致并已同步 `README.md` 许可节（D4 已裁决，架构师已回写 `README.md`、`.github/CONTRIBUTING.md` §12、`docs/ARCHITECTURE.md` §15.3、`docs/IMPLEMENTATION-SPEC.md` §6.1；**工程师**落盘 `LICENSE` 文件与 `Cargo.toml` 字段） | 无 | **受阻（D4 已裁决，待工程师落盘）** |

---

## 5. M1 / v0.2.0 工程落地（T07~T16）

| 编号 | 标题 | 对应需求 / 门禁 | 可核对验收判据 | 前置依赖 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T07 | 工作区与构建骨架（双 manifest、`build.rs`、自研图标） | FR-01、NFR-06、NFR-08；B-03/E-04（`docs/PROJECT-KICKOFF.md:338,320`）；`docs/ARCHITECTURE.md:1417-1457,1490-1517,231-386`；GATE-06/07/08；B1~B6（`docs/QA-PLAN.md:159-173`） | 根 `Cargo.toml`、`rust-toolchain.toml`、`.cargo/config.toml`、`deny.toml`、三 crate 各自 `Cargo.toml`、`crates/uninstaller-app/build.rs`、`resources/app.manifest`、`resources/app.portable.manifest`、`assets/app.ico` 齐备；B1~B4 四条 release 构建退出码 0；B5 `cargo build -p uninstaller-app --features manifest-installed,manifest-portable` **必须失败**；B6 版本一致性断言通过（`VERSION` = `[workspace.package].version` = `APP_VERSION`）；`cargo deny check` / `cargo audit` 通过或按 T02 裁定标注降级 | T01、T02、T06 | 未开始 |
| T08 | core 规则基座（类型/错误/配置/i18n/策略/搜索内核/`DbSink`） | FR-01、FR-02、FR-03、NFR-04（只读部分）、NFR-06、NFR-07；GATE-03/04；`docs/ARCHITECTURE.md:240-293`、§15.4 `:1519-1541`、§15.6 `:1566-1592` | `cargo test -p uninstaller-core` 全绿；§15.4 哈希与规则单测齐全（中文名 + 空发布者、空白折叠等价、ProductCode 有/无、零宽字符）；`cargo llvm-cov -p uninstaller-core --fail-under-lines 80` 达标；`crates/uninstaller-core/src` 无 `unsafe` | T07 | 未开始 |
| T09 | platform 数据源与能力层（`windows` feature 实测与 `muda` pin） | FR-01、FR-13、NFR-02；E-03（`docs/PROJECT-KICKOFF.md:319`）；`docs/ARCHITECTURE.md:1371-1401,1543-1564`；ADR-010 | `cargo check -p uninstaller-platform --target x86_64-pc-windows-msvc` 退出码 0；feature 实测结果回写 `docs/ARCHITECTURE.md` §15.1 与 §6 映射表；`muda` 版本已 pin；L2 契约测试同一套断言分别跑 `WindowsProvider` 与 `FakePlatformProvider` 通过（`docs/QA-PLAN.md:92`） | T08 | 未开始 |
| T10 | 扫描与去重（阶段 A/B、四类分组、大小估算、最近安装） | FR-01；AC-01-2/3/4（`docs/PRD.md:149-151`）；NFR-01（`docs/PRD.md:410`）；R-09；`docs/ROADMAP.md:131` | AC-01-2 固定用例（四类分组计数之和 = 去重后条目总数；HKLM 64 位与 `Wow6432Node` 同应用仅 1 行且来源标签数正确）；AC-01-4 损坏键/不可读路径仅 Warn + 降级标记、扫描完成率 100%；阶段 A 万级条目（缓存预热）P95 ≤3s；`apps_cache` 含 `source_fingerprint` 列（B-04） | T09 | 未开始 |
| T11 | 搜索、排序与筛选记忆 | FR-02；AC-02-1~AC-02-4（`docs/PRD.md:166-169`）；NFR-01 搜索 ≤100ms；R-09 | AC-02-1 万级条目输入变更 → 结果呈现 ≤100ms；AC-02-2 Esc 一次清空并恢复分组列表；AC-02-3 排序字段/方向/列宽重启后保持；AC-02-4 模糊匹配容忍空格/大小写/缩写且不误命中其他分组 | T08、T10（集成） | 未开始 |
| T12 | egui 应用骨架与列表 UI（含 `ui/ids.rs`） | FR-01/02/03；NFR-05（12 快捷键、33 语义 id，`docs/PRD.md:460`、`:480`）；`docs/ARCHITECTURE.md:335-373`；`docs/QA-PLAN.md` §3.6（kittest 非阻断） | `cargo run -p uninstaller-app` 首屏可交互（Win10 x64 实测）；`ui/ids.rs` 覆盖 `docs/UI-UX-SPEC.md` §10 中 M1 相关 id，且 `app-version` 与 `app-version-footer` 不重复（`docs/PRD.md:480`）；kittest 查询型断言通过 | T07、T08 | 未开始 |
| T13 | 详情面板、四项跳转与 UAC 权限框架 | FR-03（AC-03-1~03，`docs/PRD.md:186-188`）、FR-13（AC-13-1~13-3，`:381-383`）；NFR-03；R-05；B-01/E-10；E-01/E-02 与 GL 早检联动 `docs/ARCHITECTURE.md:1561` | AC-03-1 四快捷键在列表焦点触发并给反馈，Ctrl+R 定位失败降级为复制来源键；AC-03-2 非法/缺失 URL 不崩溃（仅 `http`/`https`）；AC-03-3 详情字段与数据源一致、估算大小有「估算」标记；AC-13-1~13-3 按 T05 裁决口径逐条通过，`permission-banner` 出现，权限失败日志含 §15.6 稳定错误码 | T05、T12 | 未开始 |
| T14 | 简中文案 i18n 基线（回退链与枚举校验） | FR-09 的 M1 部分（`docs/ROADMAP.md:57,126`）；NFR-06（`docs/PRD.md:483`）；AC-09-1（`:304`）；`docs/ARCHITECTURE.md:1585-1592`；R-07 | 界面无硬编码文案（评审 `crates/uninstaller-app/src/ui/**`）；缺失键回退 `zh-CN` 并记 Debug、`AppConfig.language` 非法值回退 `zh-CN` 并记 Warn（`config.language_invalid`）；键名符合 `<域>.<对象>.<动作或状态>` 且域前缀落在 `docs/ARCHITECTURE.md:1588` 的 12 个固定域内 | T08、T12 | 未开始 |
| T15 | Win7 SP1 / RDP / GL 1.1 实测与 GL 早检落点 | E-01、E-02（`docs/PROJECT-KICKOFF.md:317-318`）；R-13；NFR-02（`docs/PRD.md:429`）；`docs/QA-PLAN.md:238-239`；`docs/UI-UX-SPEC.md:368` | ENV-01/02/03/04 各一份记录（`glGetString(GL_VERSION)`、帧率、退出码）；GL < 2.0 进入独立错误界面并给出三项建议 +「保存日志」，无白屏、无静默退出；E-02 落点结论回写 `docs/ARCHITECTURE.md:1561` 或 `docs/UI-UX-SPEC.md`；若 GL ≥ 2.0 在 Win7 不可达则回写 `docs/PRD.md` NFR-02 | T07；且需 ENV-01~04 快照 VM（外部依赖 D11） | 未开始（外部依赖风险） |
| T16 | M1 出口门禁与验证 | `docs/QA-PLAN.md:820`、`docs/ROADMAP.md:127-133`；GATE-01~08；B1~B4；AC-01-1~AC-03-3、AC-13-1~13-3；TC-THEME-005 | GATE-01~08 全绿；B1~B4 通过且 B5 失败；§6.18 性能基线（TC-PERF-001~009）；§6.19 首轮冒烟（ENV-01/02/05/06/07/08/09）；`apps_cache` 命中冷启动 P95 ≤2s、首次无缓存实测值写入 M1 基准报告（`docs/PRD.md:415`）；Win7 冒烟通过且降级项已登记；无 S1/S2 未关闭 | T10~T15 | 未开始 |

---

## 6. 里程碑粗粒度任务（T18~T22，M2~M6）

> 粗粒度任务在**前一里程碑达到退出条件后**按 `docs/ROADMAP.md` 与 `docs/QA-PLAN.md` 拆为细粒度任务（编号续排 `T24` 起），拆分需主理人确认。

| 编号 | 标题 | 对应需求 / 门禁 | 可核对验收判据 | 前置依赖 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T18 | M2 / v0.3.0（粗粒度） | `docs/ROADMAP.md:135-145`；FR-04、FR-05、NFR-04、NFR-07 | 达到 M2 退出条件（`docs/ROADMAP.md:139-145`、`docs/QA-PLAN.md:113`；细化后逐条验收） | M1 达到出口条件；E-09/E-11 等架构解阻闭环（AC-05-2、超时默认动作与 `partial_path` 已按 D7 裁决回写） | 未开始 |
| T19 | M3 / v0.4.0（粗粒度） | `docs/ROADMAP.md:147-155`；FR-06、FR-07、FR-08 | 达到 M3 退出条件（细化后逐条验收） | M2 退出；E-08；`egui_kittest` 是否升级为阻断的 M3 评审（`docs/QA-PLAN.md:204`） | 未开始 |
| T20 | M4 / v0.5.0（粗粒度） | `docs/ROADMAP.md:157-166`；FR-11、FR-10、FR-14 三参数 | 达到 M4 退出条件（细化后逐条验收） | E-07、E-09；Win7 托盘最小样例结论（R-13） | 未开始 |
| T21 | M5 / v0.6.0（粗粒度） | `docs/ROADMAP.md:168-176`；FR-09、FR-12、FR-14 余两参数与打包 | 达到 M5 退出条件（细化后逐条验收） | B1~B6 全量；E-14 `installer.iss` | 未开始 |
| T22 | M6 / v1.0.0（粗粒度） | `docs/ROADMAP.md:178-187`；全量回归 + 签名 + SBOM + `LICENSE` 发布 + GA 清单（`docs/QA-PLAN.md:827-843`） | 达到 M6 退出条件（细化后逐条验收） | M5 退出 | 未开始 |

---

## 7. 待裁决事项登记（D1~D12）

| 编号 | 事项 | 状态 | 影响任务 |
| --- | --- | --- | --- |
| D1 | 任务清单粒度：A 只拆 M1 / B 一次性拆 M0~M6 | **已裁决 B**（M1 细粒度 T01~T16，M2~M6 粗粒度 T18~T22） | T17、T18~T22 |
| D2 | Rust 工具链版本：安装 1.95，或修订文档 MSRV 至本机 1.99 | **已裁决：修订 MSRV 至 1.99**（架构师已回写 `docs/ARCHITECTURE.md` §15.2/§15.3、`.github/CONTRIBUTING.md` §3、`docs/IMPLEMENTATION-SPEC.md` §6.1；工程师落 `rust-toolchain.toml` 与 `Cargo.toml`） | T01、T07 |
| D3 | 门禁工具策略：安装 `cargo-llvm-cov`/`cargo-deny`/`cargo-audit`/`cargo-cyclonedx`，或按 `docs/QA-PLAN.md` §3.2 降级并书面回写 | **已裁决：先尝试安装；安装失败则按 `docs/QA-PLAN.md` §3.2 书面降级并回写，不得静默跳过**（架构师已在 `docs/QA-PLAN.md` §3.2 与 `docs/ARCHITECTURE.md` §15.3 记录降级路径与本机实测；工程师执行） | T02、T07、T16 |
| D4 | `LICENSE` 的类型与发布时点 | **已裁决：立即以 Apache-2.0 发布**（架构师已回写 `README.md`「许可」、`.github/CONTRIBUTING.md` §12、`docs/ARCHITECTURE.md` §15.3 的 `license = "Apache-2.0"` 与 `docs/IMPLEMENTATION-SPEC.md` §6.1；工程师在仓库根落 `LICENSE`） | T03、T07 |
| D5 | Q-11 UAC 权限模型（方案 A 维持 `requireAdministrator` / 方案 B `asInvoker` + 自提权，`docs/PROJECT-KICKOFF.md:385`） | **已裁决：方案 A**（安装版维持 `requireAdministrator`，AC-13-1 与 QA B1/TC-PERM-001 不变；「拒绝 UAC 后只读」限定为 asInvoker 形态＝便携版、非管理员组登录、策略禁止提权；只读清单与写操作拦截清单见 `docs/PRD.md` AC-13-2、Q-11） | T05（已完成）、T13、T16 |
| D6 | 便携零注册表例外（`docs/PROJECT-KICKOFF.md:386`） | **已裁决：零例外硬约束**（便携版主进程与提权子进程均不写 `HKCU`/`HKLM`、系统服务与计划任务；需管理员权限的动作禁用并提示改用标准安装版；AC-12-1 口径同步为注册表/服务/计划任务写入差异为空；见 `docs/PRD.md` FR-12 规则 1/2、FR-13 规则 2、Q-12） | T05（已完成）、T21 |
| D7 | `partial_path` 处置与卸载器超时默认动作（`docs/PROJECT-KICKOFF.md:387-388`） | **已裁决：按推荐方案**（`partial_path` 强制 `risk >= caution`、默认 `caution`、系统路径升 `critical`，生成 `CleanupItem{selected:false}` 允许人工勾选并走等级 2/3 确认；超时默认「不自动执行破坏性动作」，用户未响应时暂停等待，破坏性按钮不默认聚焦；见 `docs/PRD.md` Q-13/Q-14、AC-04-2、AC-10-3） | T05（已完成）、T18 |
| D8 | Q-04（批量范围）、Q-06（签名证书）、Q-07（译文审校）、Q-08（build 号机制） | **已裁决**：Q-04 维持仅 Store Apps；Q-06 GA 前取得签名证书、M1~M5 未签名内部构建 + sha256；Q-07 维持人工审校（繁中台湾用语、缺失回退简中记 Debug）；Q-08 根 `VERSION` 唯一来源、build 号只注入展示层不回写 `VERSION`；详见 `docs/PRD.md` §8 | T05（已完成）；Q-08 另阻塞 T07 |
| D9 | 是否修订 `PROMPT.md` 以匹配当前基线数字 | **已裁决**：不改 `PROMPT.md`，基线漂移只记入 `docs/STATE.md`「已知坑」 | T17 |
| D10 | `PROMPT.md` 是否纳入 `README.md` 文档索引与仓库结构树 | **已裁决：纳入**（2026-12-30 文档体系更新：`README.md` 文档索引与仓库结构树补 `PROMPT.md` 行，`docs/PROJECT-KICKOFF.md` §4.1 同步） | T23；`docs/STATE.md`「已知坑」第 7 条 |
| D11 | 测试环境：ENV-01~16 快照 VM、性能基准机、Win7 SP1 实机可用性 | **已知坑（外部环境未验证）**：上述环境当前不可用，已写入 `docs/STATE.md` 已知坑；M1 出口门禁对缺失格标注「外部环境未验证（D11 已知坑）」且**不得记为通过**（`docs/QA-PLAN.md` §2.3、§8.1） | T15、T16 |
| D12 | M1 是否包含 `installer/installer.iss`（B-09 / E-14） | **已裁决：M1 不包含**，随 M5 的 T21 落地（`docs/IMPLEMENTATION-SPEC.md` §9.3 第 7 条） | T07、T21 |

---

## 8. 红线

1. **M0 阶段不创建 `Cargo.toml`、`Cargo.lock`、`src/`、`tests/`**：引入 Rust 工程属 M1（T07），必须先经主理人确认任务范围。
2. 不写入占位符（`PROMPT.md` §7.1 的 V4 判据）；不确定内容写「存疑 + 验证方法」，不留空表格、空格子。
3. 不在本轮改动 `VERSION`、`README.md` 版本徽章与页脚、`CHANGELOG.md` 版本小节：M0 期版本号与 build 号由主理人统一决定，不逐次升 patch（`.github/CONTRIBUTING.md:205`）。
4. 破坏性测试只在快照 VM 执行，测试数据一律带 `ru-qa-` 前缀；不得在宿主机或生产机执行注册表/服务删除。
5. 临时文件只放 `.tmp/` 且用完即删；长期产物写 `/reports/`、`/coverage/`；不删除 `rust-uninstaller.code-workspace`；不创建 `.github/readme.md`。
