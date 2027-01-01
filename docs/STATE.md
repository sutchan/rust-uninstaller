# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M1 工程落地**（`v0.2.0`，未发布）；阶段：工程师落码轮（T09 + T10）——platform 数据源与能力层、core 扫描与去重落码并完成可执行判据实测，L2 契约测试的 platform 端与 `apps_cache` SQLite 端判据受阻 |
| 本轮日期 | 2026-12-31 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | 已完成（文档基线已交付；本轮未升产品版本，`VERSION` 仍为 `0.1.0`） |
| M1 列表扫描 | v0.2.0 | **进行中**：T01/T02/T03 已完成；T07/T08 代码完成、环境判据受阻；T09/T10 本轮落码（T09 受阻于 platform 测试不可运行；`windows` feature 代码就位、回写已完成（ARCHITECTURE §15.1/§15.2/§6），运行实测值待带 SDK 环境补录；T10 受阻于 `apps_cache` SQLite 端不可编译验证）；T11~T16 未开始 |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度任务 T18~T22；`installer/installer.iss` 按 D12 随 M5 的 T21 落地） |

---

## 2. 本轮做了什么（2026-12-31：工程师落码 T09 platform 数据源与能力层 + T10 扫描与去重）

1. **T09 三视图卸载键（`crates/uninstaller-platform/src/registry/`）**：`uninstall_keys.rs`（148 行）定义 `RegistryView::{Hklm64, Hklm32, Hkcu}`，`flags()` 显式给出 `KEY_READ | KEY_WOW64_64KEY`（HKLM 64 位视图与 HKCU）与 `KEY_READ | KEY_WOW64_32KEY`（`Wow6432Node` 32 位视图），避免 WOW64 重定向混淆；32 位视图路径显式写 `SOFTWARE\WOW6432Node\...`；每条记录标注来源视图标签（`RegistryUninstall64` / `RegistryUninstall32`），供 AC-01-2 去重后来源标签计数使用。`read.rs`（154 行）读取 `DisplayName`/`Publisher`/`DisplayVersion`/`UninstallString`/`QuietUninstallString`/`ModifyPath`/`InstallLocation`/`InstallDate`/`ProductCode`/`URLInfoAbout`/`URLUpdateInfo`/`URLHelpLink` 与 `SystemComponent`/`NoRemove`/`NoModify`/`WindowsInstaller`/`EstimatedSize`；UTF-16LE 值单独解码（`decode_reg_string`），类型不符/编码异常/单键打开失败只记 `scan.source_degraded` 降级并继续（AC-01-4），`WindowsInstaller=1` 且 `ProductCode` 缺失时用键叶子 GUID 兜底。`registry/mod.rs`（48 行）汇总三视图并把降级项逐条 `tracing::warn!` 输出。
2. **T09 MSI 与 Store**：`registry/installer_products.rs`（130 行）用 `MsiEnumProductsW` 枚举产品、`MsiGetProductInfoW` 取属性；枚举返回非 `ERROR_SUCCESS`/`ERROR_NO_MORE_ITEMS` 时返回带降级原因的空结果（不假成功），单个产品属性失败只记 Warn。`appx/mod.rs`（120 行）按 `StoreScanOutcome` 返回：WinRT 调用前 `RoInitialize(RO_INIT_MULTITHREADED)` 并配对 `RoUninitialize`（`RPC_E_CHANGED_MODE` 视为复用当前 STA），`REGDB_E_CLASSNOTREG` 置 `unsupported = true`，其它失败置 `degraded = Some(原因)`；跳过框架包；遵循 Q-04「维持仅 Store Apps」。
3. **T09 图标与能力探测**：`icons/mod.rs`（124 行）`cache_dir(data_root) = data_root.join("icons")`（不硬编码系统路径），`.png`/`.ico` 走 `image` 解码缩放，其余走 `ExtractIconExW`（带索引）或 `SHGetFileInfoW`，失败记 `scan.icon_failed` 并返回 `None`；`icons/gdi.rs`（127 行）`GetIconInfo` + `GetObjectW` + `GetDIBits`（配 `GetDC(None)`/`ReleaseDC`）把 `HICON` 转 RGBA8 并最近邻缩放，位图句柄一律 `DeleteObject`。`capabilities.rs`（39 行）+ `capabilities/probe.rs`（193 行）按 ADR-010 逐项运行时探测（**不比较 Windows 版本号字符串**）：卸载键可读、`MsiEnumProductsW` 可用性、`PackageManager` 激活、`StartupApproved` 键存在、ETW `StartTraceW` + 立即 `ControlTraceW(STOP)`、任务计划 COM 连接、Restart Manager 会话、Job Object `KILL_ON_JOB_CLOSE`、`GetDpiForWindow` 导出存在（`GetModuleHandleW` + `GetProcAddress`）、当前进程提权（`TokenElevation`）。`windows_impl.rs`（157 行）把 `PlatformProvider`/`AppSourceProvider`/`IconProvider` 全部接到上述实现，构造时即调用 `probe_capabilities()`。
4. **T09 `muda` pin**：根 `Cargo.toml` 锁 `muda = "0.22.3"`（未改动版本），`crates/uninstaller-app/Cargo.toml` 以 `muda = { workspace = true }` 精确引用（带中文注释说明与 `tray-icon 0.29` 传递版本一致，防漂移）。
5. **T09 L2 契约测试共享断言**：`crates/uninstaller-core/src/provider/contract_tests.rs`（179 行，`#[cfg(any(test, feature = "test-support"))]`）提供 `assert_app_source_contract` / `assert_icon_provider_contract` / `assert_icon_data_contract` / `assert_platform_contract` / `assert_group_contract`，接受 `&dyn AppSourceProvider` 等 trait 对象并校验来源标签合法性（注册表来源键须以 `HKLM`/`HKCU` 开头且 32 位视图标 `RegistryUninstall32`）、字段无控制字符、Store 降级语义真实、`IconData.rgba.len() == width * height * 4`、`cache_key` 以 `sha256:` 开头、系统路径存在等不变量。core 侧 `provider/tests_contract.rs`（92 行）与 `scan/tests_group.rs`（92 行）用 `FakePlatformProvider` 跑同一套断言并通过；platform 侧 `src/contract_tests.rs`（98 行）用 `WindowsProvider` 跑同一套断言——**代码就位、未运行**（见 §3 第 1 条）。
6. **T10 `scan` 模块（`crates/uninstaller-core/src/scan/`，13 个源文件共 1702 行：9 个实现文件 1150 行 + 4 个测试文件 552 行，全部 ≤200 行）**：`mod.rs`（149 行：`ScanConfig`、`GroupCounts`、`ScanDegradation`、`ScanResult`、`source_fingerprint`）编排按职责拆分为 `convert.rs`（`RawAppRecord → InstalledApp`、`EstimatedSize` KB×1024、`registry_key_path`）、`convert_date.rs`（`parse_install_date("YYYYMMDD")`、`sanitize_command` 只留可执行名与 `/x` GUID）、`dedup.rs` + `dedup_merge.rs`（复用 `DedupKey::new(...).app_id()` 的既有指纹，**未改 `search::dedup` 冻结的黄金向量算法**；来源标签按 `(kind, source_key)` 去重追加、来源优先级 MSI > HKLM64 > HKLM32 > Appx > Manual、标志位取逻辑或）、`group.rs`（四类分组 `Apps`/`System`/`Hidden`/`Store`，判定顺序 Store → Hidden → System → Apps，按 `docs/DATA-MODEL.md` §3.2）、`size.rs`（`SizeBudget` 深度 8 / 条目 50_000 / 时间 2000ms，超限或读目录失败记 `scan.size_unavailable` 且不中断）、`pipeline.rs`（阶段 A 全量/缓存预热、阶段 B 补充来源 + 大小估算 + D7 清理项构造、`scan.source_degraded` 降级记录，扫描完成率恒 100%）、`cleanup.rs`（D7 落位，见第 7 条）。
7. **T10 D7 落位（本轮必做）**：`scan/cleanup.rs`（143 行）的 `escalate_partial_path` 对 `resolved=false`（`partial_path`）记录把风险抬到 `>= RiskLevel::Caution`（不降级更高的 `Critical`/`locked`），`cleanup_item_from_trace` 以 `selected: verdict.default_selected()` 生成 `CleanupItem`（`caution` 及以上默认 `false`、`rule_id = "risk.partial-path"`），`selection_totals` 统计 `totals.selected`。证据：`scan::tests_d7::partial_path_item_is_caution_and_not_selected_by_default`、`partial_path_on_protected_target_keeps_critical_locked`、`escalate_partial_path_never_downgrades_higher_risk`、`stage_b_builds_cleanup_items_and_selection_totals` 四个单测通过，断言 `risk >= Caution`、`selected == false`、`selection_totals(&[partial, exact]).selected == 1`（`partial_path` 不计入 `totals.selected`）。对应 TC 已由 QA 在 `docs/QA-PLAN.md` §6.5 登记为 `TC-LEFTOVER-013`。
8. **T10 `apps_cache` SQLite 端（B-04）**：SQLite 实现归 platform（core 只留 `DbSink` 抽象）。`crates/uninstaller-platform/src/db/schema.rs`（67 行）DDL 含 `source_fingerprint TEXT NOT NULL`、四个索引，写入语句为 `INSERT INTO apps_cache (...) VALUES (...) ON CONFLICT(id) DO UPDATE SET ...`；`db/mod.rs`（193 行）实现 `SqliteStore::{open, open_in_memory, apply_schema, upsert_apps, load_apps, current_fingerprint}` 与 `impl DbSink`（事务内写入），`db/error.rs`（32 行）归一 SQLite 错误（保留 `SqliteFailure.extended_code`）。该模块以 `#[cfg(all(windows, feature = "sqlite"))]` 隔离，默认关闭，原因与受阻记录见 §3 第 2 条。
9. **依赖与 feature 偏差**：① `crates/uninstaller-platform/Cargo.toml` 的 `rusqlite` 改为 `optional = true` 并新增 feature `sqlite = ["dep:rusqlite"]`（默认关闭）；② platform 新增依赖 `tracing = { workspace = true }`（降级日志）与 `[dev-dependencies] uninstaller-core`（带 `features = ["test-support"]`，供契约测试复用 core 的共享断言）；③ 根 `Cargo.toml` 的 `windows` feature 增列 `Win32_System_LibraryLoader`、`Win32_UI_HiDpi`（`GetProcAddress` 与 DPI 探测）。`muda` 版本未改动。
10. **自检命令与真实输出**（A 组在 `RUSTUP_TOOLCHAIN=1.99-x86_64-pc-windows-gnu RUSTFLAGS="-C linker=rust-lld"` 下执行，B 组为 MSVC 只检查不链接）：

```text
A1 cargo test -p uninstaller-core                                → test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured（含 AC-01-2、AC-01-4、D7×4、L2 契约、万级性能）
A2  cargo test -p uninstaller-core stage_a_10k -- --nocapture    → STAGE_A_10K_P95_MS=1881 (budget=3000ms, rounds=5, samples_ms=[1881, 1388, 1018, 1334, 1142], records=10000, deduped=10000)
A3  cargo fmt --all -- --check                                   → FMT_OK（退出 0）
A4  cargo clippy --workspace --all-targets -- -D warnings        → 退出 0（仅 uninstaller-app build.rs 的 cargo:warning：资源编译已跳过（missing compiler: windres））
B1  cargo check -p uninstaller-platform --target x86_64-pc-windows-msvc                        → Finished `dev` profile，退出 0
B2  cargo check -p uninstaller-platform --tests --target x86_64-pc-windows-msvc                → Finished `dev` profile，退出 0
C1  cargo test -p uninstaller-platform                           → 退出失败：error: error calling dlltool 'dlltool.exe': program not found（windows-result/windows-strings/windows-core 编译失败）
C2  cargo check -p uninstaller-platform --features sqlite --target x86_64-pc-windows-msvc     → 退出失败：libsqlite3-sys v0.41.0 构建脚本 failed to find tool "cl.exe": program not found
```

11. **未改动**：`VERSION`（仍 `0.1.0`）、README 版本徽章/页脚（`V0.1.0· build 2612301639`）、`CHANGELOG.md` 的 `[0.1.0]` 版本小节、`PROMPT.md`；本轮码已分次提交至 `30a72f5`（含 `6ea0ce5` 的重构拆分与 4 个新文件，以及 `30a72f5` 的 QA 缺陷修复与 platform 纯逻辑单测），当前工作树仅余 `crates/uninstaller-platform/src/registry/fields.rs` 的 `u32` 错误码转换修正待主理人统一提交。
12. **QA 独立验收后的源码缺陷修复（2026-12-31，Commit `30a72f5`；仅改 `crates/**` 与 `docs/STATE.md`）**：P2-1 确认重构拆分已完整落盘且全部 `.rs` ≤200 行（`crates/uninstaller-core/src/provider.rs` 200 行、`scan` 13 文件 1702 行）；P2-2 新增 `registry/fields.rs`（`FieldReader` 抽象 + `decode_reg_string`/`decode_dword`）、`registry/tests.rs`（189 行，5 个纯逻辑单测覆盖 UTF-16LE/非 REG_SZ/奇数长度/空白值、字段级降级不中断、`ERROR_ACCESS_DENIED` 标记 `limited_access`、DWORD 标志与 `WindowsInstaller` 键叶子兜底）与 `registry/tests_views.rs`（57 行，1 个三视图 `flags()`/`relative_path()`/`key_prefix()`/`source_kind()` 断言用例）；P3-1 `icons/gdi.rs` 两处 `u32::try_from` 早退前先 `cleanup_bitmaps(&info)`；P3-2 `read.rs` 将「读取字段→产出 `RawAppRecord` + 降级列表」与 `RegKey` 解耦，对 `SystemComponent`/`NoRemove`/`NoModify`/`WindowsInstaller`/`EstimatedSize` 读类型异常补 `degrade(...)`；P3-3 `scan/size.rs` 零预算分支补 `warn_degradation`；P3-4 platform 中 `scan.source_degraded`/`scan.source_access_denied`/`scan.icon_failed` 字面量改用 `uninstaller_core::errors::codes::{...}.stable`；P3-5 删除 `registry::scan_all_sources` 重复聚合入口，由 `WindowsProvider` 统一调用 `log_degradations`；P3-6 `parse_install_date` 按月内天数 + 闰年校验 `day`，新增 `install_date_validates_month_days_and_source_priority_uses_highest` 单测；P3-7 `source_priority` 改为取 `app.sources` 中最高优先级（`priority_of_kind` 最大值），同测断言低优先级追加不拉低、MSI 追加升为 5。core 单测由 73 → **74 passed**。platform 新增纯逻辑单测在缺 `dlltool.exe` 环境仍**代码就位、未运行**（`cargo check --tests --target x86_64-pc-windows-msvc` 退出 0）。

---

## 3. 已知坑

1. **L2 契约测试的 platform 端不可运行（阻塞 T09 判据）**：`cargo test -p uninstaller-platform` → `error: error calling dlltool 'dlltool.exe': program not found`（GNU host 缺 binutils，`windows-result`/`windows-strings`/`windows-core` 编译失败）；`x86_64-pc-windows-msvc` 缺 Windows SDK 10（无 `kernel32.lib`）无法链接。已用 `cargo check -p uninstaller-platform --tests --target x86_64-pc-windows-msvc` 退出 0 作为「测试代码已类型检查」的证据；`WindowsProvider` 的运行时断言（注册表三视图真实枚举、MSI、Store、图标提取、能力探测返回值）须在带 Windows SDK 的机器上实跑后补记。
2. **`apps_cache` SQLite 端不可编译验证（阻塞 T10 的 B-04 运行判据）**：`cargo check -p uninstaller-platform --features sqlite --target x86_64-pc-windows-msvc` → `libsqlite3-sys v0.41.0` 的 `cc-rs` 报 `failed to find tool "cl.exe": program not found`（本机 `cl.exe` 在 VS 安装目录内但不在 PATH，且缺 Windows SDK 的 `INCLUDE` 头文件）。因此 `sqlite` feature 下的代码与 `apps_cache_ddl_has_source_fingerprint_and_upsert_is_idempotent` 测试**只做过人工核对（DDL 含 `source_fingerprint TEXT NOT NULL`、写入为 `ON CONFLICT(id) DO UPDATE`），未编译、未运行**；该 feature 已设为默认关闭，避免阻断 T09 的 `--target x86_64-pc-windows-msvc` 类型检查。
3. **`windows` feature 代码就位、回写已完成（ARCHITECTURE §15.1/§15.2/§6），运行实测值待带 SDK 环境补录**：ADR-010 的运行时能力探测代码已就位，架构师已完成 `docs/ARCHITECTURE.md` §15.1/§15.2/§6 的文档映射回写；但 12 项探测都是真机运行时行为，本环境无法运行 platform 二进制，故实测值须在带 SDK 的环境补录（本文件不作「计数已同步」表述）。
4. **MSVC 链接不可用（延续）**：本机两套 MSVC 工具集（VS 2022 BuildTools `14.44.35207`、VS 18 Community `14.52.37025`）均含 `link.exe`，但**无 Windows SDK 10**（无 `kernel32.lib`/`rc.exe`/`mt.exe`），`x86_64-pc-windows-msvc` 不可链接；GNU host PATH 无 `dlltool.exe`。可行验证路径沿用：GNU + `RUSTFLAGS="-C linker=rust-lld"` 下 `cargo test -p uninstaller-core`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo fmt --all -- --check`；platform 只做 `cargo check --target x86_64-pc-windows-msvc`。
5. **覆盖率不可实测（GATE-04 降级 ③，延续）**：`cargo llvm-cov -p uninstaller-core` → `error[E0463]: can't find crate for profiler_builtins`（GNU std 不带 profiler_builtins，MSVC 缺 SDK 不可链接）。**覆盖率判据受阻未验证，延后到具备可插桩工具链的环境执行，不得记为通过**；本轮新增的 `scan` 模块（13 个源文件 1702 行）与 platform 代码同样未纳入覆盖率统计，缺口须在 T16 前补测。
6. **万级性能口径**：`STAGE_A_10K_P95_MS=1881`（`samples_ms=[1881, 1388, 1018, 1334, 1142]`）是 `dev` profile 下纯逻辑（归一化 + 去重 + 分组）5 轮采样的 P95，不访问真实注册表/文件系统，也不含 UI 与图标；`docs/PRD.md:416` 的「缓存预热后 P95 ≤3s」含端到端口径，仍需 T16 的 TC-PERF 在基准机复测。
7. **文件行数红线**：`crates/uninstaller-core/src/provider.rs` 恰为 200 行（压缩了模块级文档注释的换行），`crates/uninstaller-platform/src/db/mod.rs` 193 行、`capabilities/probe.rs` 193 行——后续往这三个文件加内容须先拆分。
8. **`#[cfg(all(windows, feature = "sqlite"))]` 的连带影响**：`db` 模块在非 Windows 目标或未开 feature 时整块不参与编译，`platform` 的 `pub mod db` 声明同样带该 cfg；新增依赖 `tracing` 在 platform 内只用于降级日志，`tracing::warn!` 未配 subscriber（由 app 层统一初始化，T12 落码时接）。
9. **单测断言口径校正**：`parse_install_date("20261231")` 的期望值按 PowerShell `[DateTimeOffset]::Parse('2026-12-31T00:00:00Z').ToUnixTimeSeconds()` 实测为 `1798675200`（原写 `1798694400` 有误，已改）；AC-01-2 夹具须给 `system_component=true` 的记录配卸载命令才命中 `System` 分组，否则按 §3.2 落入 `Hidden`。
10. **外部环境未验证（D11 延续）**：ENV-01~ENV-16 快照 VM、性能基准机、Win7 SP1 实机与 RDP 会话仍不可用；`installer/installer.iss` 按 D12 不随 M1（归 T21）。

---

## 4. 下一步

- **需主理人推进**：① 安装 Windows SDK（或提供带 SDK 的 Windows runner）解阻 `cargo test -p uninstaller-platform`、`cargo check --features sqlite`、B1~B4 与 `cargo llvm-cov`；② 提交本轮剩余工作树改动（`crates/uninstaller-platform/src/registry/fields.rs` 的 `u32` 错误码转换修正；此前代码已分次提交至 `30a72f5`，QA 缺陷修复与文档同步均已入库）；③ 决定 T09/T10 的环境判据是否先行放行，让 T11「搜索、排序与筛选记忆」并行开工。
- **需 QA**：T09/T10 独立验收，并在 `docs/QA-PLAN.md` §6 登记 D7 的 `partial_path` TC（`resolved=false` → `risk >= caution` 且 `selected=false`，不计入 `totals.selected`）。
- **需架构师**：`windows` feature 与依赖回写已完成（`docs/ARCHITECTURE.md` §15.1/§15.2/§6，含 `rusqlite` 改为 `sqlite` feature、platform 新增 `tracing` 依赖），运行实测值待带 SDK 环境补录；仓库文件计数与目录树已由架构师同步。
- **下一轮工程师任务**：`docs/TASKS.md` §5 第一条未完成且未被阻塞的任务 = **T11 搜索、排序与筛选记忆**（复用本轮 `scan` 输出的 `InstalledApp` 与四类分组）。
- **版本**：本轮保持 `0.1.0` / `V0.1.0· build 2612301639` **不升版**；待 T16「M1 出口门禁」通过时统一升 `0.2.0`，并同步 `VERSION`、`README.md` 徽章与页脚、`CHANGELOG.md` 版本小节、全部文档信息表与 `Cargo.toml` 的 `[workspace.package].version`。

---

## 5. 本轮改动文件

| 文件 | 动作 / 行数 |
| --- | --- |
| `crates/uninstaller-core/src/scan/mod.rs` | 新增（149 行）：`ScanConfig`/`GroupCounts`/`ScanDegradation`/`ScanResult`/`source_fingerprint`，子模块声明 |
| `crates/uninstaller-core/src/scan/convert.rs` | 新增（157 行）：`RawAppRecord → InstalledApp` 字段转换与大小/日期/架构归一 |
| `crates/uninstaller-core/src/scan/convert_date.rs` | 新增（62 行）：`parse_install_date`、`sanitize_command`、`non_empty` |
| `crates/uninstaller-core/src/scan/dedup.rs` | 新增（122 行）：去重合并与来源标签聚合（AC-01-2） |
| `crates/uninstaller-core/src/scan/dedup_merge.rs` | 新增（107 行）：来源优先级、缺失字段补齐、来源追加、排序 |
| `crates/uninstaller-core/src/scan/group.rs` | 新增（130 行）：四类分组判定与分组计数 |
| `crates/uninstaller-core/src/scan/size.rs` | 新增（94 行）：阶段 B 大小估算预算与 `scan.size_unavailable` 降级 |
| `crates/uninstaller-core/src/scan/cleanup.rs` | 新增（143 行）：**D7 落位**（`escalate_partial_path`、`cleanup_item_from_trace`、`selection_totals`） |
| `crates/uninstaller-core/src/scan/pipeline.rs` | 新增（186 行）：阶段 A（缓存预热/快速扫描）与阶段 B（补充来源 + 估算 + 清理项）编排 |
| `crates/uninstaller-core/src/scan/tests.rs` | 新增（191 行）：AC-01-2、AC-01-4、大小估算用例 |
| `crates/uninstaller-core/src/scan/tests_group.rs` | 新增（92 行）：分组/日期/缓存指纹与 L2 契约断言自检 |
| `crates/uninstaller-core/src/scan/tests_d7.rs` | 新增（176 行）：D7 `partial_path` 四个用例 |
| `crates/uninstaller-core/src/scan/tests_perf.rs` | 新增（93 行）：万级条目 5 轮采样取 P95 |
| `crates/uninstaller-core/src/provider.rs` | 修改（200 行）：挂出 `contract_tests` 模块（`#[cfg(any(test, feature = "test-support"))]`） |
| `crates/uninstaller-core/src/provider/contract_tests.rs` | 新增（179 行）：L2 共享契约断言（source / icon / platform / group） |
| `crates/uninstaller-core/src/provider/tests_contract.rs` | 新增（92 行）：core 侧用 `FakePlatformProvider` 跑同一套断言 |
| `crates/uninstaller-platform/Cargo.toml` | 修改：`rusqlite` 改 optional + `sqlite` feature、新增 `tracing`、新增 `[dev-dependencies] uninstaller-core`（`test-support`） |
| `crates/uninstaller-platform/src/lib.rs` | 修改（57 行）：新增 `appx`/`capabilities`/`db`/`icons`/`registry`/`win` 模块与 `tests`/`contract_tests` |
| `crates/uninstaller-platform/src/windows_impl.rs` | 修改（157 行）：`WindowsProvider` 实现 `PlatformProvider` + `AppSourceProvider` + `IconProvider`，构造即探测能力 |
| `crates/uninstaller-platform/src/appx/mod.rs` | 新增（120 行）：Store 包枚举与 `StoreScanOutcome` 降级语义（Q-04） |
| `crates/uninstaller-platform/src/capabilities.rs` | 新增（39 行）：`probe_capabilities()` 汇总 12 项运行时探测（ADR-010） |
| `crates/uninstaller-platform/src/capabilities/probe.rs` | 新增（193 行）：逐项 Win32 探测实现 |
| `crates/uninstaller-platform/src/icons/mod.rs` | 新增（124 行）：图标提取与 `cache_dir`（数据根下） |
| `crates/uninstaller-platform/src/icons/gdi.rs` | 新增（127 行）：`HICON` → RGBA8（`GetIconInfo`/`GetObjectW`/`GetDIBits`） |
| `crates/uninstaller-platform/src/registry/mod.rs` | 新增（48 行）：三视图扫描汇总与降级日志 |
| `crates/uninstaller-platform/src/registry/read.rs` | 新增（154 行）：字段读取与 `RawAppRecord` 构造、字段级降级 |
| `crates/uninstaller-platform/src/registry/uninstall_keys.rs` | 新增（148 行）：三视图枚举与 `KEY_WOW64_64KEY`/`KEY_WOW64_32KEY` 隔离 |
| `crates/uninstaller-platform/src/registry/installer_products.rs` | 新增（130 行）：`MsiEnumProductsW` 产品枚举与降级 |
| `crates/uninstaller-platform/src/win/mod.rs` | 新增（73 行）：`to_wide`/`from_wide_*`/`io_error_tag`/`join_reg_path` |
| `crates/uninstaller-platform/src/db/mod.rs` | 新增（193 行，`feature = "sqlite"`）：`SqliteStore` 与 `impl DbSink` |
| `crates/uninstaller-platform/src/db/schema.rs` | 新增（67 行，`feature = "sqlite"`）：`apps_cache` DDL（`source_fingerprint TEXT NOT NULL`）与 `ON CONFLICT(id) DO UPDATE` |
| `crates/uninstaller-platform/src/db/error.rs` | 新增（32 行，`feature = "sqlite"`）：SQLite 错误归一 |
| `crates/uninstaller-platform/src/tests.rs` | 新增（18 行）：`map_win32_error` 稳定码单测 |
| `crates/uninstaller-platform/src/contract_tests.rs` | 新增（98 行）：platform 侧 L2 契约测试（`WindowsProvider`，未运行）+ `apps_cache` DDL 测试（`sqlite` feature，未运行） |
| `Cargo.toml`（根） | 修改：`windows` feature 增列 `Win32_System_LibraryLoader`、`Win32_UI_HiDpi`（`muda = "0.22.3"` 未改动） |
| `crates/uninstaller-app/Cargo.toml` | 修改：新增 `muda = { workspace = true }`（pin 验收点） |
| `Cargo.lock` | 修改（随新增依赖更新） |
| `docs/TASKS.md` | 修改：T09/T10 状态改「受阻」并写明卡点与已完成项 |
| `CHANGELOG.md` | 修改：`[Unreleased]` 增补本轮 T09/T10 条目（不新增版本小节） |
| `docs/STATE.md` | 修改：本轮状态（工程师 T09/T10 落码轮，本文件） |

> `VERSION`、README 徽章/页脚、`CHANGELOG.md` 的 `[0.1.0]` 版本小节、`PROMPT.md` 均**未改动**（本轮不升版）；`docs/ARCHITECTURE.md` §15.1/§15.2/§6 的 `windows` feature 代码就位、回写已完成（仓库计数与目录树由架构师同步），运行实测值待带 SDK 环境补录；本轮代码与文档已分次提交至 `30a72f5`（含 `6ea0ce5` 的重构拆分与 4 个新文件），仅 `crates/uninstaller-platform/src/registry/fields.rs` 的 `u32` 错误码转换修正留待主理人随下一提交纳入。
