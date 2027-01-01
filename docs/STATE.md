# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M1 工程落地**（`v0.2.0`，未发布）；阶段：工程师落码轮（T11）——搜索、排序与筛选记忆的 core 侧落码并实测，UI 侧接线随 T12；T01/T02/T03 已完成，T07/T08/T09/T10 代码完成、环境判据受阻未闭，T12~T16 未开始 |
| 本轮日期 | 2027-01-01 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | 已完成（文档基线已交付；本轮未升产品版本，`VERSION` 仍为 `0.1.0`） |
| M1 列表扫描 | v0.2.0 | **进行中**：T01/T02/T03 已完成；T07/T08 代码完成、环境判据受阻；T09/T10 落码、platform 运行判据与 `apps_cache` SQLite 端受阻；**T11 core 侧本轮落码并实测、UI 侧待 T12 接线**；T12~T16 未开始 |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度任务 T18~T22；`installer/installer.iss` 按 D12 随 M5 的 T21 落地） |

> 已完成轮次归档（细节见 `CHANGELOG.md` `[Unreleased]` 与提交 `30a72f5`）：2026-12-31 工程师 T09/T10 落码轮——platform 三视图卸载键/MSI/Store/图标/12 项运行时能力探测、core `scan` 模块 13 文件 1702 行、D7 `partial_path` 落位、`apps_cache` SQLite 端（`sqlite` feature 默认关闭）。

---

## 2. 本轮做了什么（2027-01-01：工程师落码 T11 搜索、排序与筛选记忆 — core 侧）

1. **搜索词规范化 `crates/uninstaller-core/src/search/query.rs`（63 行）**：`Query { raw, norm, truncated }`，`Query::new` 先按**字符**取前 `MAX_QUERY_CHARS = 256`（不切坏多字节字符，PRD FR-02 异常分支），再由 `normalize_name` 产出 `norm`；`is_empty()` 为空查询语义（不过滤）、`normalized()` 供匹配。单测覆盖 300 个中文字符截断、全角/零宽/多空格归一。
2. **排序 `search/sort.rs`（68 行）**：`compare_apps(a, b, SortState)` / `sort_apps(&mut [InstalledApp])` / `sorted_indices(&[InstalledApp])`（视图借用原切片不克隆条目）。口径固化：名称 / 大小 / 安装日期 / 更新日期 × 升降序；**未知值（`None`）恒排末尾且不随方向翻转**（降序不会把「未知」顶到最前）；主键相同按归一化名称升序、再按 `id` 升序兜底，保证同一数据每次排序结果一致。
3. **列表视图模型 `search/view.rs`（152 行）+ `search/view_rows.rs`（45 行）**：`ListView` 持有搜索词、`Filter`、`SortState`、`ColumnLayout`。`set_query`（AC-02-1 数据入口）、`clear_query` 返回「是否确有内容被清空」（**AC-02-2 的 Esc 语义**，一次清空）、`set_group` 只换分组并**保留搜索词/筛选/排序**（TC-SEARCH-004）、`toggle_sort`（同列翻转方向、跨列切新列取升序）、`set_column_px`（低于 `MIN_COLUMN_PX = 48` 或非有限值一律夹到下限，返回实际生效值）、`persist_into(&mut AppConfig)`（AC-02-3 写回 `sorting`/`columns`）、`from_config`（重启复原）。`rows()` 两套排序口径：搜索词空按 `SortState`；非空先按匹配得分降序、同分再按 `SortState`（相关度优先，缩写命中不被同分噪声压后）。另提供 `empty_state()`（`NoMatch` 供「无匹配 + 清空搜索」）与 `group_total()`（Esc 恢复后的分组长度）。
4. **模糊匹配性能重构 `search/fuzzy.rs`（132 行，接口向后兼容）**：新增预编译 `Matcher`——查询归一化与分词**只在循环外做一次**，单条条目只在原字符串上做字符扫描（不拼接、不分配中间串；ASCII 走 `to_ascii_lowercase`），整串奖励只看归一化名称。`fuzzy_match` / `fuzzy_match_fields` 保留原签名，内部复用 `Matcher`。
5. **筛选入口抽层 `search/filter.rs`（92 行）**：抽出 `passes(app, filter)` 与 `filter_apps(apps, filter)`（不含搜索词的候选集），`search` 复用同一判定，避免「筛选」在两处各写一遍导致口径漂移。
6. **测试与夹具**：新增 `search/testkit.rs`（条目夹具）、`search/tests_query.rs`（TC-SEARCH-001 缩写/空白/大小写、TC-SEARCH-005 300 字符截断、TC-SEARCH-006 全角/零宽/多空格与跨分组不误命中、发布者与安装路径可搜）、`search/tests_sort.rs`（四字段×双方向、未知值恒末尾、同名按 `id` 兜底、`sorted_indices` 与就地排序同口径）、`search/tests_view.rs`（AC-02-2 Esc 恢复分组列表、TC-SEARCH-004 筛选与切分组记忆、空态、AC-02-3 排序/列宽经 `config.json` 序列化→`parse_config_json`→`from_config` 往返一致、列宽夹取与排序翻转）、`search/tests_perf_view.rs`（万级 10 000 条含排序的 5 轮 P95）。
7. **判据实测**（A 组在 `RUSTUP_TOOLCHAIN=1.99-x86_64-pc-windows-gnu RUSTFLAGS="-C linker=rust-lld"` 下执行）：

```text
A1 cargo test -p uninstaller-core                        → test result: ok. 90 passed; 0 failed; 0 ignored（本轮 74 → 90，新增 16 条）
A2 cargo test -p uninstaller-core --release search_10k   → SEARCH_10K_P95_MS=13（samples_ms=[8, 6, 6, 13, 8]，budget=100ms，entries=10000，matched=523）
A3 cargo test -p uninstaller-core -- --nocapture         → SEARCH_10K_P95_MS=137（dev profile，仅 ≤400ms 退步护栏）；STAGE_A_10K_P95_MS=1414（沿用预算 3000ms）
A4 cargo fmt --all -- --check                            → FMT_CHECK_EXIT=0
A5 cargo clippy --workspace --all-targets -- -D warnings  → CLIPPY_EXIT=0（仅 uninstaller-app build.rs 的 cargo:warning：资源编译已跳过（missing compiler: windres））
```

8. **未闭合项（不提前结算，随 T12）**：`search-box` 输入到绘制的端到端计时（AC-02-1 的「呈现」段，基准机口径在 T16 的 TC-PERF-004 复测）、Esc 按键绑定（AC-02-2 UI 侧）、`sort-header` 拖拽与列宽联动（AC-02-3 UI 侧）、`filter-bar` 三个开关与计数（TC-SEARCH-004）。
9. **未改动**：`VERSION`（仍 `0.1.0`）、`README.md` 版本徽章/页脚（`V0.1.0· build 2612301639`）、`CHANGELOG.md` 的 `[0.1.0]` 版本小节、`PROMPT.md`；本轮 `crates/**` 与三份文档（`docs/TASKS.md`、`docs/STATE.md`、`CHANGELOG.md`）改动已提交为 `feat(core): 实现搜索词截断、排序与列表视图记忆 (T11)`（12 文件 +255/−167，仓库最新一次提交）。注：本轮期间的中间态曾被外部自动提交为 `08ac08d`（仅含骨架版本），最终口径以该提交为准。

---

## 3. 已知坑

1. **T11 的 ≤100ms 判据只在优化构建成立（新）**：`dev` profile 下万级搜索 P95 实测 137ms（`samples_ms=[137, 116, 83, 72, 71]`），`--release`（`opt-level = "s"` + `lto = "thin"`）为 13ms。`search/tests_perf_view.rs` 因此按 `cfg!(debug_assertions)` 切换预算：release 判 100ms、dev 只判 400ms 退步护栏，并在输出里打印 `profile`。**验收引用必须是 release 数字**，`dev` 数字不得写进 AC-02-1 结论。
2. **`fuzzy_match_fields` 的整串奖励语义收窄（新）**：奖励（完全相等/包含/前缀）现在只对**首个字段（名称）**生效，不再对「名称+发布者+路径」拼接串生效；命中判定仍是逐 token 子序列扫描全部字段。改动后 `search::tests_filter` 既有断言全部保持通过，但若后续用例依赖「发布者包含查询串」取奖励分，需按新口径改写。
3. **筛选开关不落盘（新）**：`Filter` 的 `traced_only` / `recent_only` 只在 `ListView` 内存中保持（切分组保留），**不写入 `config.json`**——`docs/USER-GUIDE.md` 配置表的持久化项只有 `sorting` / `columns`，未裁决新增配置字段前不扩 schema。
4. **L2 契约测试的 platform 端不可运行（延续，阻塞 T09 判据）**：`cargo test -p uninstaller-platform` → `error: error calling dlltool 'dlltool.exe': program not found`；`x86_64-pc-windows-msvc` 缺 Windows SDK 10（无 `kernel32.lib`）无法链接。仅以 `cargo check -p uninstaller-platform --tests --target x86_64-pc-windows-msvc` 退出 0 作为「测试代码已类型检查」的证据。
5. **`apps_cache` SQLite 端不可编译验证（延续，阻塞 T10 的 B-04 运行判据）**：`cargo check -p uninstaller-platform --features sqlite --target x86_64-pc-windows-msvc` → `libsqlite3-sys v0.41.0` 的 `cc-rs` 报 `failed to find tool "cl.exe": program not found`；该 feature 默认关闭。
6. **MSVC 链接不可用（延续）**：两套 MSVC 工具集均无 Windows SDK 10，`x86_64-pc-windows-msvc` 不可链接；GNU host PATH 无 `dlltool.exe`。可行路径沿用 GNU + `RUSTFLAGS="-C linker=rust-lld"` 的 `cargo test -p uninstaller-core` / `cargo clippy` / `cargo fmt`。
7. **覆盖率不可实测（GATE-04 降级 ③，延续）**：`cargo llvm-cov -p uninstaller-core` → `error[E0463]: can't find crate for profiler_builtins`。**覆盖率判据受阻未验证，不得记为通过**；本轮新增的 `search` 9 个文件同样未纳入统计，缺口须在 T16 前补测。
8. **万级性能口径（更新）**：`SEARCH_10K_P95_MS=13`（release）与 `STAGE_A_10K_P95_MS=1414`（dev，纯逻辑归一化+去重+分组）都**不含 UI 与图标**；`docs/PRD.md:416` 的端到端口径（缓存预热后列表 ≤3s、搜索 ≤100ms）仍需 T16 在基准机复测。10 000 条合成的搜索用例在并行测试下会与 `scan::tests_perf` 争 CPU（本轮默认并行实测 `STAGE_A_10K_P95_MS=1414`，仍达标），建议性能项单线程复跑（`-- --test-threads=1`）留档。
9. **文件行数红线**：`crates/uninstaller-core/src/provider.rs` 恰为 200 行，`crates/uninstaller-core/src/search/tests.rs` 186 行、`search/view.rs` 152 行——后续往这三处加内容须先拆分。
10. **外部环境未验证（D11 延续）**：ENV-01~ENV-16 快照 VM、性能基准机、Win7 SP1 实机与 RDP 会话仍不可用；`installer/installer.iss` 按 D12 不随 M1（归 T21）。

---

## 4. 下一步

- **需主理人推进**：① 安装 Windows SDK（或提供带 SDK 的 runner）解阻 `cargo test -p uninstaller-platform`、`--features sqlite` 与 `cargo llvm-cov`；② 对 T11「core 已落码、UI 随 T12」的拆分方式给出口径（是否允许 T11 与 T12 并行推进）。本轮改动已提交（最新一次提交），无需再提交。
- **需 QA**：T11 core 侧独立验收（`search::tests_view` / `tests_sort` / `tests_query` / `tests_perf_view`），并确认 `TC-SEARCH-001~006` 的 core 段与 UI 段分别归属 T11 / T12。
- **需架构师**：`search` 模块新增的 `query`/`sort`/`view`/`view_rows`/`testkit`/`tests_query`/`tests_sort`/`tests_view`/`tests_perf_view` 与公开 `Matcher` API 需回写 `docs/ARCHITECTURE.md` §3/§9.1 模块表与 `docs/API-REFERENCE.md`；`docs/DATA-MODEL.md` 未增字段，无数据模型变更。
- **下一轮工程师任务**：`docs/TASKS.md` §5 第一条「未开始且未被阻塞」的任务 = **T12 egui 应用骨架与列表 UI（含 `ui/ids.rs`）**，并顺带闭合 T11 的 UI 段（`search-box` 计时、Esc 绑定、`sort-header` 拖拽、`filter-bar` 开关）。
- **版本**：本轮保持 `0.1.0` / `V0.1.0· build 2612301639` **不升版**；待 T16「M1 出口门禁」通过时统一升 `0.2.0`，并同步 `VERSION`、`README.md` 徽章与页脚、`CHANGELOG.md` 版本小节、全部文档信息表与 `Cargo.toml` 的 `[workspace.package].version`。

---

## 5. 本轮改动文件

| 文件 | 动作 / 行数 |
| --- | --- |
| `crates/uninstaller-core/src/search/query.rs` | 新增（63 行）：`Query`、`MAX_QUERY_CHARS`，256 字符截断与归一化 |
| `crates/uninstaller-core/src/search/sort.rs` | 新增（68 行）：`compare_apps` / `sort_apps` / `sorted_indices`，未知值恒末尾 |
| `crates/uninstaller-core/src/search/view.rs` | 新增（152 行）：`ListView`、`ColumnKind`、`EmptyState`、`MIN_COLUMN_PX` |
| `crates/uninstaller-core/src/search/view_rows.rs` | 新增（45 行）：`rows` / `empty_state` / `group_total` |
| `crates/uninstaller-core/src/search/fuzzy.rs` | 修改（132 行）：新增预编译 `Matcher`，每次查询只归一化一次、逐条目零中间串分配 |
| `crates/uninstaller-core/src/search/filter.rs` | 修改（92 行）：抽出 `passes` / `filter_apps`，`search` 复用 `Matcher` |
| `crates/uninstaller-core/src/search/mod.rs` | 修改（37 行）：挂出 `query`/`sort`/`view`/`view_rows` 与测试模块、补导出 |
| `crates/uninstaller-core/src/search/testkit.rs` | 新增（73 行）：条目夹具 |
| `crates/uninstaller-core/src/search/tests_query.rs` | 新增（60 行）：TC-SEARCH-001/005/006 核心段 |
| `crates/uninstaller-core/src/search/tests_sort.rs` | 新增（101 行）：四字段×双方向与兜底一致性 |
| `crates/uninstaller-core/src/search/tests_view.rs` | 新增（117 行）：AC-02-2、AC-02-3、TC-SEARCH-004 |
| `crates/uninstaller-core/src/search/tests_perf_view.rs` | 新增（79 行）：万级搜索 P95（release 判据 / dev 护栏） |
| `docs/TASKS.md` | 修改：T11 状态改「进行中（core 侧已落码实测、UI 随 T12）」并写明已完成项与未闭合项 |
| `docs/STATE.md` | 修改：本轮状态（工程师 T11 轮，本文件） |
| `CHANGELOG.md` | 修改：`[Unreleased]` 增补本轮 T11 条目（不新增版本小节） |

> `VERSION`、`README.md` 徽章/页脚、`CHANGELOG.md` 的 `[0.1.0]` 版本小节、`PROMPT.md` 均**未改动**（本轮不升版）；`docs/ARCHITECTURE.md`、`docs/API-REFERENCE.md` 的 `search` 模块表回写待架构师轮；`docs/DATA-MODEL.md` 无变更。
