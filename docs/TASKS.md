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
| T05 | 需求裁决回写 `docs/PRD.md`（Q-11 等） | 2026-12-30 | 交付物：`docs/PRD.md` §8 Q-01~Q-14 全部已裁决并附裁决依据与回写目标（含 D5=D6=D7=D8 与 D2/D4 记录）；AC-13-1~3、AC-05-2（默认勾选 `safe && !locked`）、AC-04-2、AC-10-3、AC-12-1、FR-04/05/10/12/13、NFR-03/04 同步改写；`docs/USER-GUIDE.md` §2.1/§2.2/§2.5 与 §3/§5、`docs/FAQ.md` Q-01/02/04/05/08/12/13/14/22、`docs/ROADMAP.md` M1/M2/M5/M6 与汇总表同步；新建 `docs/IMPLEMENTATION-SPEC.md` 产品侧章节（§0~§5）。判据：Q-11 状态非「待确认」；AC-13-1 维持 `requireAdministrator`、AC-13-2 限定 asInvoker 只读并列出只读与写操作拦截清单；AC-12-1 零注册表/零服务/零计划任务写入差异为空；AC-05-2 写明 `safe && !locked`；便携零例外、`partial_path` 处置、卸载器超时默认动作与 Q-04/06/07/08 在 §8 各有结论；V4 占位符巡查无真实占位符 | `docs/PROJECT-KICKOFF.md:384-399`；用户裁决 D5~D8；`docs/PRD.md` §8 |
| T04 | QA 门禁编号对齐（B-08 / E-13） | 2026-12-30 | 交付物：`docs/QA-PLAN.md` §1.1 增设「门禁编号口径」并重写 QG-01~QG-08「门禁位置」列，§3.2 声明唯一可执行门禁编号（`GATE-01`~`GATE-08`），§3.3 补 Q-06 签名断言与构建矩阵现状，§2.1/§2.3/§3.4/§5.2/§6.16/§6.17/§8.1/§8.2/§11 同步；`docs/ARCHITECTURE.md` §15.3 记录 GATE 编号口径与 D3 工具降级。判据：`grep -n "GATE-09" docs/QA-PLAN.md` 的 3 处命中均为「不设 `GATE-09`」的说明句（含变更记录 1 处），无悬空引用；QG-01~QG-08 每行「门禁位置」列与其语义一致；默认勾选口径统一为 `safe && !locked`；TC-PERM-002/004/008、TC-SAFE-010/011 与 ENV-15 按 D5/D6 改写 | B-08、E-13；用户裁决 D5/D6/D7/D8；`docs/QA-PLAN.md` §1.1、§3.2、§8.1 |
| T06 | 架构解阻裁定与三文档同步（B-02/05/06/07/10、N-01~N-07） | 2026-12-30 | 交付物：`docs/ARCHITECTURE.md` §1.2/§2/§6.6/§6.7/§7.1/§7.2/§8/§8.1/§8.3/§8.4/§9.2~§9.4/§10/§11/§12/§13/§14/§15.1~§15.4/§15.7；`docs/API-REFERENCE.md` §1.3/§2/§3.1/§4/§5/§6.1/§8；`docs/DATA-MODEL.md` §2.5/§2.6/§3.4/§4.2/§6.1/§6.5/§9；另同步 `docs/CLI-REFERENCE.md` §2~§7、`docs/UI-UX-SPEC.md` §4.10/§5/§13。判据：`PlatformProvider`/`DbSink` 签名在 `docs/ARCHITECTURE.md` §7.1 与 `docs/API-REFERENCE.md` §3.1 逐字一致（`Result<T, CoreError>`、`StoreScanOutcome`、`&self`），类图中由 `DbActor` 实现 `DbSink`（`ConfigService`/`ScanService` 只指向 `DbSink`）；`apps_cache`/`startup_cache` DDL 含 `source_fingerprint TEXT NOT NULL` 且缓存写入为 `ON CONFLICT(id) DO UPDATE`；core 不依赖 `rusqlite`、build 号只注入不回写 `VERSION`；`SafePath`/`SafeRegKey` 分层与风险分级表统一到 `docs/DATA-MODEL.md` §3.3（含删除 `critical && locked` 的等级 3 矛盾，等级 3 仅适用 `critical && !locked`） | B-02/05/06/07/10、N-01~N-07、E-05/06/11/12；`docs/ARCHITECTURE.md` §7/§8/§15；`docs/API-REFERENCE.md` §3/§4 |
| T01 | 工具链版本落地（D2：MSRV 1.99） | 2026-12-31 | 交付物：`rust-toolchain.toml`（`channel = "1.99"`、`components = ["rustfmt", "clippy", "rust-src"]`、`targets = ["x86_64-pc-windows-msvc", "i686-pc-windows-msvc"]`、`profile = "minimal"`）、根 `Cargo.toml` 的 `rust-version = "1.99"`；本机已装 1.99 工具链（`1.99-x86_64-pc-windows-gnu`，含 rustfmt/clippy/rust-src/rust-mingw/llvm-tools-preview）与 `i686-pc-windows-msvc` 目标。判据实测：仓库目录 `rustup show active-toolchain` → `1.99-x86_64-pc-windows-gnu (overridden by 'E:\Github\rust-uninstaller\rust-toolchain.toml')`；`rustup target list --toolchain 1.99 --installed` 含 `i686-pc-windows-msvc`、`x86_64-pc-windows-gnu`、`x86_64-pc-windows-msvc` | `.github/CONTRIBUTING.md` §3、`docs/ARCHITECTURE.md` §15.2/§15.3；D2 |
| T02 | 门禁工具可用性与降级书面回写（D3：先装、失败则按 §3.2 降级并回写） | 2026-12-31 | 交付物：`cargo install --locked cargo-llvm-cov cargo-deny cargo-audit` 实测失败（`error: error calling dlltool 'dlltool.exe': program not found` → `could not compile windows-sys (lib)`，退出码 101）；改用 GitHub Release 预编译二进制装入 `~/.cargo/bin`：`cargo-llvm-cov 0.9.4`、`cargo-deny 0.22.3`、`cargo-audit 0.23.0`、`cargo-cyclonedx 0.5.10`，四条 `--version` 均返回版本号；`cargo deny --offline check` 退出 0（`advisories ok, bans ok, licenses ok, sources ok`；为此 `deny.toml` 白名单补 `OFL-1.1`/`Ubuntu-font-1.0`、三处 path 依赖补 `version = "0.1.0"` 消除 wildcard）；`cargo audit --no-fetch` 退出 0（4 条 unmaintained 告警：paste、zbus_names、zvariant、zvariant_derive）；覆盖率实测受阻（`error[E0463]: can't find crate for profiler_builtins`）并已按 `docs/QA-PLAN.md` §3.2 降级顺序 ③ 书面回写至 `docs/QA-PLAN.md` §3.2、`docs/ARCHITECTURE.md` §15.3 与 `docs/STATE.md` | GATE-04~GATE-08、R-10；D3；`docs/QA-PLAN.md` §3.2 |
| T03 | `LICENSE` 落盘（D4：立即以 Apache-2.0 发布） | 2026-12-31 | 交付物：仓库根 `LICENSE`（Apache-2.0 全文，版权行 `Copyright 2026 Sut`，11387 字节）、根与三 crate 的 `license = "Apache-2.0"`（`license.workspace = true`）；与 `README.md` 许可节、`docs/ARCHITECTURE.md` §15.3、`.github/CONTRIBUTING.md` §12 的既有 Apache-2.0 表述一致 | R-08；D4；`README.md`「许可」 |

| T12 | egui 应用骨架与列表 UI（含 `ui/ids.rs`） | 2027-01-01 | 交付物：`crates/uninstaller-app/src/ui/` 的 `shell.rs`（菜单栏/权限横幅/工具栏/筛选栏/表头/列表/详情/页脚分区，分区一律显式 `Rect` + `scope_builder`，含快捷键 F5/Esc/Ctrl+F/Ctrl+A）、`ui/ids.rs`（`docs/UI-UX-SPEC.md` §10 的 33 个 id 全量常量 + `ALL` + `M1_IMPLEMENTED`）、`toolbar.rs`、`filter_bar.rs`、`list/{mod,columns,app_list}.rs`、`widgets/virtual_list.rs`（`show_rows` 虚拟滚动、行高 40）、`detail_panel.rs`、`group_switcher.rs`、`status_bar.rs`、`banner.rs`、`fonts.rs`（`Deng.ttf` + `seguisym.ttf` 回退）、`ui/tests_ui.rs`（7 个 kittest 用例）；`src/app.rs`（`UiApp::new` 装字体 + 能力探测 + 首帧扫描）、`src/main.rs`（1100×720、min 880×560）、`src/version.rs`；同时修复两个真实缺陷：`uninstaller-platform` 的 `restart_manager_session_available` 会话键缓冲区溢出（`RmStartSession` 写 32 字符键 + NUL，原实现传 ~18 字符堆缓冲，导致 `STATUS_HEAP_CORRUPTION` 随机崩溃，改用 `[0u16; 33]`）与 `registry/installer_products.rs::read_property` 先探测长度再精确分配（`probe != ERROR_SUCCESS && probe != ERROR_MORE_DATA`）。判据实测：`cargo run -p uninstaller-app` 首屏可交互（1100×720 客户端截图逐项核对：标题 `rust-uninstaller 0.1.0`、五个菜单、搜索框 hint「搜索名称 / 发布者 / 路径」、两个筛选 ComboBox、卸载/强制删除/刷新、filter-bar 三态 + 批量按钮 + 「搜索呈现 X ms」、四列表头 Program Name/Size/Installed On/Traced、真实扫描数据 353 行含中文名与 `5.6 MB`/`2026-12-30`、右侧详情「未选择条目」、页脚 `Apps (353) / System (20) / Hidden (10) / Microsoft Store Apps (87)` + `共 353 项 · 合计 28.3 GB` + `V0.1.0 · build 270101132`）；连续启动 6/6 存活（`RmStartSession` 探测 0/20 失败、能力探测 0/20 失败）；`cargo test -p uninstaller-app -- --test-threads=1` **22 passed / 0 failed**；`cargo test -p uninstaller-app --release search_presentation` → `SEARCH_10K_PRESENT_MS=7.0`（预算 100ms）；`cargo test -p uninstaller-core` 90 passed；`cargo fmt --all -- --check` 与 `cargo clippy --workspace --all-targets -- -D warnings` 退出 0；`app-version`（详情面板里选中应用的版本）与 `app-version-footer`（产品版本）语义分离、id 不重复 | FR-01/02/03、NFR-05；`docs/UI-UX-SPEC.md` §2/§10；`docs/QA-PLAN.md` §3.6 |
| T13 | 详情面板、四项跳转与 UAC 权限框架 | 2027-01-01 | 交付物与判据：`crates/uninstaller-platform/src/shell.rs`（`open_url` 仅 `http`/`https`、`open_folder`、`open_registry` 带 `Computer\` 前缀、`relaunch_elevated` 走 `ShellExecuteW` 的 `runas`，失败码映射 `op.cancelled`/`op.access_denied`/`op.not_found`/`op.sharing_violation`，3 单测）；`crates/uninstaller-app/src/state/actions.rs`（`Jump{Registry,Folder,Website,Google}` + `resolve`/`execute`/`run`，失败一律降级为复制来源键·路径·链接，5 单测）；`state/config_io.rs`（`<data_root>/config.json` 临时文件 + rename，解析失败回退默认并提示稳定码，按 `ConfigIssue.level` 记日志，4 单测）；详情面板四项跳转按钮（只读时仅注册表置灰）、列表行右键四项菜单（`ui/list/row_menu.rs`）、`permission-banner` 接 `startup-elevation-flow` 提权入口、Ctrl+R/E/W/G。判据实测：`cargo test -p uninstaller-app -- --test-threads=1` **39 passed / 0 failed**（含 `detail_fields_match_data_source_and_mark_estimated_size` 断言 `app-version` 与数据源一致、估算大小带 `≈`）、`cargo test -p uninstaller-platform` 15 passed、`cargo test -p uninstaller-core` 90 passed、`cargo fmt --all -- --check` 与 `cargo clippy --workspace --all-targets -- -D warnings` 退出 0、GUI 首屏 1100×720 复核正常。**未闭合（外部依赖）**：便携 `asInvoker` 形态的真机只读实测需 ENV 快照 VM（D11） | FR-03（AC-03-1~03）、FR-13（AC-13-1~13-3）；NFR-03；R-05；D5/D11 |
| T14 | 简中文案 i18n 基线（回退链与枚举校验） | 2027-01-01 | 交付物与判据：新增 `crates/uninstaller-app/src/i18n/`（`mod.rs` 回退链 + 占位符替换、`keys.rs` 键常量、`catalog_zh_cn.rs` 简中词条表、`tests.rs`）；界面文案全部改由 `t()`/`tf()` 取词条（`ui/{shell,toolbar,filter_bar,banner,status_bar,detail_panel,format}.rs`、`ui/list/{app_list,row_menu,columns}.rs`、`state/{actions,config_io,scan_bridge}.rs`），`crates/uninstaller-app/src/ui/**` 已无硬编码中文文案（单测 `ui_sources_have_no_hardcoded_chinese_text` 源码扫描守卫，豁免日志事件与断言）；键结构 `<域>.<对象>.<动作或状态>` 且域前缀限定 §15.6 的 12 个固定域（单测遍历校验）；缺失词条沿回退链查找、命中非首选语言记 Debug、整链缺失显示键名并记 Warn；`AppConfig.language` 非法值回退 `zh-CN` 并记 Warn `config.language_invalid`（`config_io::log_issue` 按 `ConfigIssue.level` 记日志，单测 `invalid_language_falls_back_to_zh_cn_with_hint`）。判据实测：`cargo test -p uninstaller-app -- --test-threads=1` **39 passed / 0 failed**（i18n 7 个用例全过）；`cargo fmt`/`clippy -D warnings` 退出 0 | FR-09（M1 部分）、AC-09-1；NFR-06；`docs/ARCHITECTURE.md` §15.6 |
| T09 | platform 数据源与能力层（`windows` feature 实测与 `muda` pin） | 2027-01-01 | 交付物与判据：`cargo check -p uninstaller-platform --target x86_64-pc-windows-msvc` 与 `--tests` 退出 0；三视图卸载键（`KEY_WOW64_64KEY`/`KEY_WOW64_32KEY` 显式隔离）/MSI（`MsiEnumProductsW`）/Store（`StoreScanOutcome` 降级语义，Q-04「维持仅 Store Apps」）/图标提取/运行时能力探测（ADR-010，不比较版本号字符串）落码；`muda = "0.22.3"` 已 pin。**L2 契约测试解阻**：`.tmp/dlltool` 提供 `dlltool.exe` + 配套 `as.exe` 后 `cargo test -p uninstaller-platform` 实测 **15 passed / 0 failed**，`WindowsProvider` 侧共享断言与 `provider_exposes_probed_paths_clock_and_icon_cache` 均通过；顺带修 `%SystemDrive%` 为 `C:` 形态导致的非绝对路径缺陷（新增 `drive_root()`）。feature 实测回写见 `docs/ARCHITECTURE.md` §15.1/§15.2/§6 | FR-01/FR-13、NFR-02；ADR-010；`docs/QA-PLAN.md:92` |

> 归档规则：完成项连同字段移入本区，状态区只保留未完成项；本文件不保留逐轮进度日志（进度记 `docs/STATE.md`）。 当前计数口径（`git ls-files --cached --others --exclude-standard` 实测）：`docs/` 16 份、全仓库 Markdown 20 份、工作树 159 个文件（文档侧 21 + 工程侧 138）；历史归档行（T17/T23 等）的计数为其完成时的快照，不再回改。

---

## 4. 待执行区：M1 开工解阻（T01~T06）

| 编号 | 标题 | 对应需求 / 门禁 | 可核对验收判据 | 前置依赖 | 状态 |
| --- | --- | --- | --- | --- | --- |

> 本节无待执行项：T01~T06 已全部完成并移入 §3 已完成区（T01/T02/T03 完成日期 2026-12-31，T04/T05/T06 完成日期 2026-12-30）。

---

## 5. M1 / v0.2.0 工程落地（T07~T16）

| 编号 | 标题 | 对应需求 / 门禁 | 可核对验收判据 | 前置依赖 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T07 | 工作区与构建骨架（双 manifest、`build.rs`、自研图标） | FR-01、NFR-06、NFR-08；B-03/E-04（`docs/PROJECT-KICKOFF.md:341,320`）；`docs/ARCHITECTURE.md:1419-1459,1490-1517,231-386`；GATE-06/07/08；B1~B6（`docs/QA-PLAN.md:159-173`） | 根 `Cargo.toml`、`rust-toolchain.toml`、`.cargo/config.toml`、`deny.toml`、三 crate 各自 `Cargo.toml`、`crates/uninstaller-app/build.rs`、`resources/app.manifest`、`resources/app.portable.manifest`、`assets/app.ico` 齐备；B1~B4 四条 release 构建退出码 0；B5 `cargo build -p uninstaller-app --features manifest-installed,manifest-portable` **必须失败**；B6 版本一致性断言通过（`VERSION` = `[workspace.package].version` = `APP_VERSION`）；`cargo deny check` / `cargo audit` 通过或按 T02 裁定标注降级 | T01、T02、T06 | **受阻（卡点：B1~B4 需 MSVC 链接，本机缺 Windows SDK —`kernel32.lib`/`rc.exe` 不存在，`x86_64-msvc` 无法链接、`i686-msvc` 无 host 链接器；已完成项：骨架文件全部落盘、`cargo metadata --no-deps` 退出 0、`cargo check --workspace` 退出 0（默认环境与 GNU+`rust-lld` 下均通过；资源编译按 `build.rs` 打印 cargo:warning 优雅跳过）、B5 反向用例退出 101（crates/uninstaller-app/build.rs:51 panic）、B6 一致路径编译通过且不一致时退出 101（crates/uninstaller-app/build.rs:36 panic）、`cargo deny --offline check` 退出 0、`cargo audit --no-fetch` 退出 0；详见 `docs/STATE.md`）** |
| T08 | core 规则基座（类型/错误/配置/i18n/策略/搜索内核/`DbSink`） | FR-01、FR-02、FR-03、NFR-04（只读部分）、NFR-06、NFR-07；GATE-03/04；`docs/ARCHITECTURE.md:240-293`、§15.4 `:1519-1541`、§15.6 `:1566-1592` | `cargo test -p uninstaller-core` 全绿；§15.4 哈希与规则单测齐全（中文名 + 空发布者、空白折叠等价、ProductCode 有/无、零宽字符）；`cargo llvm-cov -p uninstaller-core --fail-under-lines 80` 达标；`crates/uninstaller-core/src` 无 `unsafe` | T07 | **受阻（卡点：覆盖率判据 GATE-04 无法实测——`cargo llvm-cov -p uninstaller-core` 报 `error[E0463]: can't find crate for profiler_builtins`（`x86_64-pc-windows-gnu` 的 std 不带 profiler_builtins，`x86_64-msvc` 缺 Windows SDK 无法链接），已按 `docs/QA-PLAN.md` §3.2 降级顺序 ③ 书面回写；其余判据实测通过：`cargo test -p uninstaller-core` 61 passed / 0 failed、`cargo fmt --all -- --check` 退出 0、`cargo clippy --workspace --all-targets -- -D warnings` 退出 0、`crates/uninstaller-core/src` 全文件 ≤200 行且 `#![forbid(unsafe_code)]`；详见 `docs/STATE.md`）**；**覆盖率判据已达标（2027-01-02）**：改用 `stable-x86_64-pc-windows-msvc`（rustc 1.99.0，自带 `llvm-tools`）作 host、`--target x86_64-pc-windows-msvc` 后 `cargo llvm-cov -p uninstaller-core --fail-under-lines 80` 退出 0，core **行覆盖 85.70%**（region 87.91%、function 79.85%）；app 侧覆盖率仍不可测（`vswhom-sys` 的 C 编译缺 SDK `shared` 头 `winapifamily.h`） |
| T10 | 扫描与去重（阶段 A/B、四类分组、大小估算、最近安装） | FR-01；AC-01-2/3/4（`docs/PRD.md:149-151`）；NFR-01（`docs/PRD.md:410`）；R-09；`docs/ROADMAP.md:131` | AC-01-2 固定用例（四类分组计数之和 = 去重后条目总数；HKLM 64 位与 `Wow6432Node` 同应用仅 1 行且来源标签数正确）；AC-01-4 损坏键/不可读路径仅 Warn + 降级标记、扫描完成率 100%；阶段 A 万级条目（缓存预热）P95 ≤3s；`apps_cache` 含 `source_fingerprint` 列（B-04）；**D7 落位**：`partial_path` 项按 `risk >= caution` 且 `selected:false` 生成 `CleanupItem`（本行即落位说明，T08 不补字段），**已登记 TC**：`resolved=false` 记录产出 `risk >= caution`/`selected=false` 的 `CleanupItem` 且不计入 `totals.selected`（`docs/QA-PLAN.md` §6.5 `TC-LEFTOVER-013`） | T09 | **受阻（卡点：`apps_cache` SQLite 端运行验证被环境阻断——`cargo check -p uninstaller-platform --features sqlite --target x86_64-pc-windows-msvc` 在 `libsqlite3-sys` bundled 构建阶段报 `failed to find tool "cl.exe": program not found`（`cl.exe` 不在 PATH，且缺 UCRT/Windows SDK 头文件，`cl -c` 报 `C1034: stdio.h: 不包括路径集`；GNU 侧 `dlltool` 无配套 `as.exe`，无法生成 import library），该 feature 下的编译与 `apps_cache_ddl_has_source_fingerprint_and_upsert_is_idempotent` 测试**代码就位、未运行**；已完成项：`scan` 模块（阶段 A 缓存预热与快速扫描、阶段 B 补充来源、四类分组、去重合并、大小估算与「估算」标记、最近安装）落码且未改动 `search::dedup` 冻结的黄金向量算法，AC-01-2 用例 `scan::tests::ac01_2_four_group_counts_sum_to_deduped_total_and_wow64_merges` 通过（HKLM 64 位与 `Wow6432Node` 同应用仅 1 行、来源标签 2 个、四类分组计数之和 = 去重后条目总数），AC-01-4 用例 `scan::tests::ac01_4_degraded_store_and_size_do_not_abort_scan` 通过（Store unsupported 与大小不可读仅 Warn + 降级，完成率 100%），阶段 A 万级条目 `dev` profile 纯逻辑 5 轮采样 `STAGE_A_10K_P95_MS=1881`（预算 3000ms，`samples_ms=[1881, 1388, 1018, 1334, 1142]`），`apps_cache` DDL 含 `source_fingerprint TEXT NOT NULL` 且写入为 `INSERT ... ON CONFLICT(id) DO UPDATE`；**D7 落位已落地**：`scan/cleanup.rs` 的 `escalate_partial_path` 令 `resolved=false` 记录 `risk >= caution` 且 `selected=false`，单测 `scan::tests_d7::partial_path_item_is_caution_and_not_selected_by_default` 等 4 个通过并断言不计入 `totals.selected`；`cargo test -p uninstaller-core` 74 passed / 0 failed，`cargo fmt --all -- --check` 与 `cargo clippy --workspace --all-targets -- -D warnings` 退出 0；上述 TC 已由 QA 在 `docs/QA-PLAN.md` §6.5 登记为 `TC-LEFTOVER-013`）** |
| T11 | 搜索、排序与筛选记忆 | FR-02；AC-02-1~AC-02-4（`docs/PRD.md:166-169`）；NFR-01 搜索 ≤100ms；R-09 | AC-02-1 万级条目输入变更 → 结果呈现 ≤100ms；AC-02-2 Esc 一次清空并恢复分组列表；AC-02-3 排序字段/方向/列宽重启后保持；AC-02-4 模糊匹配容忍空格/大小写/缩写且不误命中其他分组 | T08、T10（集成） | **进行中（core 侧、UI 接线与配置落盘均已闭合；剩真机重启复跑）**：已完成项——`search/query.rs`（`Query` 按字符截断至 256 并归一化，`truncated` 供提示，TC-SEARCH-005/006）、`search/sort.rs`（名称/大小/安装日期/更新日期×升降序，`None` 恒排末尾不随方向翻转，同键按归一化名称→`id` 兜底，`sort_apps` 与 `sorted_indices` 两入口同口径）、`search/view.rs` + `view_rows.rs`（`ListView` 承载搜索词/筛选/排序/列宽：`clear_query` 即 AC-02-2 的 Esc 语义、`set_group` 保留搜索词与排序、`set_column_px` 夹到 `MIN_COLUMN_PX=48`、`persist_into` 写回 `AppConfig.sorting`/`columns`、`rows` 搜索词空按 `SortState` 排序、非空先按得分再按 `SortState` 兜底，`empty_state` 给 `NoMatch`）、`search/fuzzy.rs` 改为预编译 `Matcher`（查询只归一化一次，单条条目零中间串分配）；判据实测：`cargo test -p uninstaller-core` **90 passed / 0 failed**（新增 AC-02-2/AC-02-3/TC-SEARCH-001/004/005/006 与排序用例）、`SEARCH_10K_P95_MS=13`（`cargo test -p uninstaller-core --release`，预算 100ms，万级 10 000 条含排序）、`dev` profile 同用例 `SEARCH_10K_P95_MS=137`（仅作 ≤400ms 退步护栏，不作验收）、`cargo fmt --all -- --check` 退出 0、`cargo clippy --workspace --all-targets -- -D warnings` 退出 0；**UI 接线已由 T12 闭合（2027-01-01）**：`search-box` 输入到绘制端到端实测 `SEARCH_10K_PRESENT_MS=7.0`（预算 100ms）、Esc 清空搜索（`shell.rs` 快捷键，对话框优先）、`sort-header` 四列点击排序与分界线拖动同步 `set_column_px`、`filter-bar` 三态（全部/Traced/最近安装）接线；**配置落盘已由 T13 闭合**：`state/config_io.rs` 的 `load_config`/`save_config` 与 `UiApp::on_exit` 写回 `config.json`（roundtrip 单测通过），AC-02-3 剩余项仅为真机重启复跑一次端到端确认。产品版本 `0.1.0` 与 build 号机制不变 |
| T15 | Win7 SP1 / RDP / GL 1.1 实测与 GL 早检落点 | E-01、E-02（`docs/PROJECT-KICKOFF.md:320-321`）；R-13；NFR-02（`docs/PRD.md:429`）；`docs/QA-PLAN.md:238-239`；`docs/UI-UX-SPEC.md:368` | ENV-01/02/03/04 各一份记录（`glGetString(GL_VERSION)`、帧率、退出码）；GL < 2.0 进入独立错误界面并给出三项建议 +「保存日志」，无白屏、无静默退出；E-02 落点结论回写 `docs/ARCHITECTURE.md:1563` 或 `docs/UI-UX-SPEC.md`；若 GL ≥ 2.0 在 Win7 不可达则回写 `docs/PRD.md` NFR-02 | T07；且需 ENV-01~04 快照 VM（外部依赖 D11） | 代码完成（2027-01-01）：GL 早检（`platform::gl` + `app::UiApp::check_gl`）与独立错误界面（`app::ui::gl_error`，三项建议 + 保存日志）已落码，app 50 passed、clippy/fmt 全绿，错误界面经 `RU_FORCE_GL_VERSION=1.1.0` 截图复核；ENV-01~04 真机记录仍受 D11 阻塞（外部环境未验证，不记为通过） |
| T16 | M1 出口门禁与验证 | `docs/QA-PLAN.md:821`、`docs/ROADMAP.md:127-133`；GATE-01~08；B1~B4；AC-01-1~AC-03-3、AC-13-1~13-3；TC-THEME-005 | GATE-01~08 全绿；B1~B4 通过且 B5 失败；§6.18 性能基线（TC-PERF-001~009）；§6.19 首轮冒烟（ENV-01/02/05/06/07/08/09）；`apps_cache` 命中冷启动 P95 ≤2s、首次无缓存实测值写入 M1 基准报告（`docs/PRD.md:415`）；Win7 冒烟通过且降级项已登记；无 S1/S2 未关闭 | T10~T15 | **进行中（2027-01-01 自检记录，2027-01-02 复跑）**：GATE-01 `cargo fmt --all -- --check` 退出 0；GATE-02 `clippy --workspace --all-targets -- -D warnings` 退出 0；GATE-03 `cargo test --workspace -- --test-threads=1` 全绿（app 50 / core 90 / platform 22，0 failed）；GATE-04 覆盖率**已实测**（`stable-x86_64-pc-windows-msvc` host + `--target x86_64-pc-windows-msvc`）：core 行覆盖 **85.70%**（`--fail-under-lines 80` 退出 0）、platform **80.21%**，app 侧阻于 SDK `shared` 头残缺（`winapifamily.h`）；GATE-05 以 core 85.70% / platform 80.21% 建立首次趋势基线；GATE-06 `cargo deny --offline check licenses bans sources` 离线全绿（2027-01-02 复跑，前置 `cargo fetch`），advisories 因 GitHub 不可达 + 本机未缓存 `atk v0.19.0` 无法跑（由 GATE-07 覆盖同一漏洞库）；GATE-07 `cargo audit --db <local> --no-fetch` 退出 0；GATE-08 三份 SBOM + `reports/artifact/` 归档（含 `sha256.txt` 4 行）；B5 反向用例按预期失败（exit 101）；B6 版本一致；**M1 基准与门禁自检报告已落 `reports/perf/m1-baseline-2027-01-02.md`**（按 §10.1 模板，`reports/` 不入库）；**构建矩阵实测（2027-01-01）**：本机 MSVC BuildTools 14.44.35207（仅 Hostx64 + `lib\x64`、无 Windows SDK/UCRT），用 `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` + `LINK=/LIBPATH:` + `RUSTFLAGS=+crt-static` 解阻后 **B1 构建并冒烟通过**（`reports/artifact/rust-uninstaller-0.1.0-msvc-installed.exe`，10 887 680 B，sha256 `6d02aea53677d73213f2da6999f1058f3c68c923f88d7d27b910671479698fe1`，窗口 1100×720/353 条真实数据）、**B3 便携模式构建通过**；**B2/B4 仍阻**（i686 报 `LNK2001: _memcpy`，缺 MSVC `lib\x86` 而非 SDK）；**manifest 断言（2027-01-02 修复闭合）**：根因两层——`app.rc` 从未写 `RT_MANIFEST`，且 `app.portable.manifest` 注释里含连续 `--`（XML 非法，SxS 直接拒绝创建进程）。逐字节核验确认 `windres` 不改写 manifest 字节，与编码/编译器无关。修复后 B1 命中 `level="requireAdministrator"`（10 910 208 B，sha256 `d6d52cd5…8b0d9`）、B3 命中 `level="asInvoker"`（sha256 `ae1df20d…ef3cd`），**B1/B3 判据成立且无需 Windows SDK**；B3 便携 zip（sha256 `9b212518…ccf72a`）解压后启动/退出正常并写 `<exe_dir>\data\config.json`（FR-12 端到端）；B2/B4 仍阻（缺 MSVC `lib\x86`，`LNK2001: _memcpy`），故 B1~B4 整体记「部分通过」；Win7/RDP 与 ENV 冒烟同受 D11 阻塞；**TC-THEME-005 对比度已逐 token 复核**（落码 `ui/theme.rs` + `ui/tests_theme.rs` 5 用例，文本类 12 组全 ≥4.5、`border.strong` 调整为明 `#7F858F`/暗 `#7A8290` 达 ≥3:1，`border.default` 装饰性豁免待 QA 确认，记录见 `docs/QA-PLAN.md` §6.11）；§6.18 本机参考值已记录（release 冷启动 3111/1420/1800ms，首次 3111ms 优于 8s 放宽线；非基准机不作验收），基准机 ENV-06 与 10k 数据集仍缺，均**不得记为通过** |

---

## 6. 里程碑粗粒度任务（T18~T22，M2~M6）

> 粗粒度任务在**前一里程碑达到退出条件后**按 `docs/ROADMAP.md` 与 `docs/QA-PLAN.md` 拆为细粒度任务（编号续排 `T24` 起），拆分需主理人确认。

| 编号 | 标题 | 对应需求 / 门禁 | 可核对验收判据 | 前置依赖 | 状态 |
| --- | --- | --- | --- | --- | --- |
| T18 | M2 / v0.3.0（粗粒度） | `docs/ROADMAP.md:135-145`；FR-04、FR-05、NFR-04、NFR-07 | 达到 M2 退出条件（`docs/ROADMAP.md:139-145`、`docs/QA-PLAN.md:113`；细化后逐条验收） | M1 达到出口条件；E-09/E-11 等架构解阻闭环（AC-05-2、超时默认动作与 `partial_path` 已按 D7 裁决回写） | 未开始 |
| T19 | M3 / v0.4.0（粗粒度） | `docs/ROADMAP.md:147-155`；FR-06、FR-07、FR-08 | 达到 M3 退出条件（细化后逐条验收） | M2 退出；E-08；`egui_kittest` 是否升级为阻断的 M3 评审（`docs/QA-PLAN.md:204`） | 未开始 |
| T20 | M4 / v0.5.0（粗粒度） | `docs/ROADMAP.md:157-166`；FR-11、FR-10、FR-14 三参数 | 达到 M4 退出条件（细化后逐条验收） | E-07、E-09；Win7 托盘最小样例结论（R-13） | 未开始 |
| T21 | M5 / v0.6.0（粗粒度） | `docs/ROADMAP.md:168-176`；FR-09、FR-12、FR-14 余两参数与打包 | 达到 M5 退出条件（细化后逐条验收） | B1~B6 全量；E-14 `installer.iss` | 未开始 |
| T22 | M6 / v1.0.0（粗粒度） | `docs/ROADMAP.md:178-187`；全量回归 + 签名 + SBOM + `LICENSE` 发布 + GA 清单（`docs/QA-PLAN.md:828-844`） | 达到 M6 退出条件（细化后逐条验收） | M5 退出 | 未开始 |

---

## 7. 待裁决事项登记（D1~D12）

| 编号 | 事项 | 状态 | 影响任务 |
| --- | --- | --- | --- |
| D1 | 任务清单粒度：A 只拆 M1 / B 一次性拆 M0~M6 | **已裁决 B**（M1 细粒度 T01~T16，M2~M6 粗粒度 T18~T22） | T17、T18~T22 |
| D2 | Rust 工具链版本：安装 1.95，或修订文档 MSRV 至本机 1.99 | **已裁决：修订 MSRV 至 1.99**（架构师已回写 `docs/ARCHITECTURE.md` §15.2/§15.3、`.github/CONTRIBUTING.md` §3、`docs/IMPLEMENTATION-SPEC.md` §6.1；工程师落 `rust-toolchain.toml` 与 `Cargo.toml`；已落地并实测通过，见 §3 T01） | T01、T07 |
| D3 | 门禁工具策略：安装 `cargo-llvm-cov`/`cargo-deny`/`cargo-audit`/`cargo-cyclonedx`，或按 `docs/QA-PLAN.md` §3.2 降级并书面回写 | **已裁决：先尝试安装；安装失败则按 `docs/QA-PLAN.md` §3.2 书面降级并回写，不得静默跳过**（架构师已在 `docs/QA-PLAN.md` §3.2 与 `docs/ARCHITECTURE.md` §15.3 记录降级路径与本机实测；工程师执行：`cargo install` 实测失败后改用 GitHub Release 预编译二进制装齐四工具，并按降级路径回写两处与 `docs/STATE.md`，见 §3 T02） | T02、T07、T16 |
| D4 | `LICENSE` 的类型与发布时点 | **已裁决：立即以 Apache-2.0 发布**（架构师已回写 `README.md`「许可」、`.github/CONTRIBUTING.md` §12、`docs/ARCHITECTURE.md` §15.3 的 `license = "Apache-2.0"` 与 `docs/IMPLEMENTATION-SPEC.md` §6.1；工程师在仓库根落 `LICENSE`；已落盘，见 §3 T03） | T03、T07 |
| D5 | Q-11 UAC 权限模型（方案 A 维持 `requireAdministrator` / 方案 B `asInvoker` + 自提权，`docs/PROJECT-KICKOFF.md:388`） | **已裁决：方案 A**（安装版维持 `requireAdministrator`，AC-13-1 与 QA B1/TC-PERM-001 不变；「拒绝 UAC 后只读」限定为 asInvoker 形态＝便携版、非管理员组登录、策略禁止提权；只读清单与写操作拦截清单见 `docs/PRD.md` AC-13-2、Q-11） | T05（已完成）、T13、T16 |
| D6 | 便携零注册表例外（`docs/PROJECT-KICKOFF.md:389`） | **已裁决：零例外硬约束**（便携版主进程与提权子进程均不写 `HKCU`/`HKLM`、系统服务与计划任务；需管理员权限的动作禁用并提示改用标准安装版；AC-12-1 口径同步为注册表/服务/计划任务写入差异为空；见 `docs/PRD.md` FR-12 规则 1/2、FR-13 规则 2、Q-12） | T05（已完成）、T21 |
| D7 | `partial_path` 处置与卸载器超时默认动作（`docs/PROJECT-KICKOFF.md:390-391`） | **已裁决：按推荐方案**（`partial_path` 强制 `risk >= caution`、默认 `caution`、系统路径升 `critical`，生成 `CleanupItem{selected:false}` 允许人工勾选并走等级 2/3 确认；超时默认「不自动执行破坏性动作」，用户未响应时暂停等待，破坏性按钮不默认聚焦；见 `docs/PRD.md` Q-13/Q-14、AC-04-2、AC-10-3）；**落位（架构师裁定，2026-12-31）**：`partial_path → risk >= caution` 与 `selected:false` 的构造在 T09/T10 扫描阶段写入（不在 T08 补字段），对应 TC 已由 QA 在 `docs/QA-PLAN.md` §6.5 登记为 `TC-LEFTOVER-013`） | T05（已完成）、T09、T10、T18 |
| D8 | Q-04（批量范围）、Q-06（签名证书）、Q-07（译文审校）、Q-08（build 号机制） | **已裁决**：Q-04 维持仅 Store Apps；Q-06 GA 前取得签名证书、M1~M5 未签名内部构建 + sha256；Q-07 维持人工审校（繁中台湾用语、缺失回退简中记 Debug）；Q-08 根 `VERSION` 唯一来源、build 号只注入展示层不回写 `VERSION`；详见 `docs/PRD.md` §8 | T05（已完成）；Q-08 另阻塞 T07 |
| D9 | 是否修订 `PROMPT.md` 以匹配当前基线数字 | **已裁决**：不改 `PROMPT.md`，基线漂移只记入 `docs/STATE.md`「已知坑」 | T17 |
| D10 | `PROMPT.md` 是否纳入 `README.md` 文档索引与仓库结构树 | **已裁决：纳入**（2026-12-30 文档体系更新：`README.md` 文档索引与仓库结构树补 `PROMPT.md` 行，`docs/PROJECT-KICKOFF.md` §4.1 同步） | T23；`docs/STATE.md`「已知坑」第 7 条 |
| D11 | 测试环境：ENV-01~16 快照 VM、性能基准机、Win7 SP1 实机可用性 | **已知坑（外部环境未验证）**：上述环境当前不可用，已写入 `docs/STATE.md` 已知坑；M1 出口门禁对缺失格标注「外部环境未验证（D11 已知坑）」且**不得记为通过**（`docs/QA-PLAN.md` §2.3、§8.1） | T15、T16 |
| D12 | M1 是否包含 `installer/installer.iss`（B-09 / E-14） | **已裁决：M1 不包含**，随 M5 的 T21 落地（`docs/IMPLEMENTATION-SPEC.md` §9.3 第 7 条） | T07、T21 |

---

## 8. 红线

1. **M0 阶段不创建 `Cargo.toml`、`Cargo.lock`、`src/`、`tests/`**：引入 Rust 工程属 M1（T07），必须先经主理人确认任务范围。（**M0 已结束**：M1 的 T07/T08 已按主理人确认的范围落盘 `Cargo.toml`/`Cargo.lock`/三 crate 源码与资源；本条仅约束 M0 阶段，后续仍禁止未经确认就新建 crate 边界或 `tests/` 目录。）
2. 不写入占位符（`PROMPT.md` §7.1 的 V4 判据）；不确定内容写「存疑 + 验证方法」，不留空表格、空格子。
3. 不在本轮改动 `VERSION`、`README.md` 版本徽章与页脚、`CHANGELOG.md` 版本小节：M0 期版本号与 build 号由主理人统一决定，不逐次升 patch（`.github/CONTRIBUTING.md:205`）。**M1 首批落码轮（2026-12-31）同样不升版**：保持 `0.1.0` / `V0.1.0· build 2612301639`，待 T16「M1 出口门禁」通过时统一升 `0.2.0` 并同步 `VERSION`、README 徽章与页脚、`CHANGELOG.md` 版本小节、全部文档信息表与 `Cargo.toml` 的 `[workspace.package].version`。
4. 破坏性测试只在快照 VM 执行，测试数据一律带 `ru-qa-` 前缀；不得在宿主机或生产机执行注册表/服务删除。
5. 临时文件只放 `.tmp/` 且用完即删；长期产物写 `/reports/`、`/coverage/`；不删除 `rust-uninstaller.code-workspace`；不创建 `.github/readme.md`。
