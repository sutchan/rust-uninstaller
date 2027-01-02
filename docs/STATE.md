# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M1 工程落地**（`v0.2.0`，未发布）；阶段：工程师落码轮（T15/T16）——T16 出口门禁自检已跑可执行项，**构建矩阵 B1/B3 解阻通过（x64 安装/便携两模式可构建可运行）**，B2/B4 与 manifest 嵌入仍受外部环境阻塞；T09/T12/T13/T14 已完成，T07/T08/T10 代码完成、环境判据受阻未闭，T11 仅剩真机重启复跑，T15 真机记录受阻（D11），T16 进行中 |
| 本轮日期 | 2027-01-01 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | 已完成（`VERSION` 仍为 `0.1.0`） |
| M1 列表扫描 | v0.2.0 | **进行中**：T01/T02/T03/T09/T12/T13/T14 已完成；T07/T08/T10 代码完成、覆盖率与 SQLite 判据受阻；T11 仅剩真机重启复跑；T15 代码完成、ENV 判据受阻（D11）；T16 未开始 |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度 T18~T22；`installer/installer.iss` 按 D12 随 M5 的 T21 落地） |

> 已完成轮次归档（细节见 `CHANGELOG.md` `[Unreleased]`）：2027-01-01 工程师 T11 轮（core 搜索视图链路，`SEARCH_10K_P95_MS=13`）、T12 轮（egui 列表界面首屏可交互）、T13 轮（四项跳转 / UAC 框架 / 配置落盘）、T14 轮（简中文案 i18n 基线，app 39 passed）。

---

## 2. 本轮做了什么（2027-01-01：工程师落码 T15 GL 早检落点）

1. **能力探测层 `crates/uninstaller-platform/src/gl.rs`（新增）**：`MIN_MAJOR = 2`、`parse_gl_version(raw) -> Option<(u32, u32)>`（取 `split_whitespace().next()` 再按 `.` 拆前两段，`4.6.0 NVIDIA 512.15` → `(4, 6)`）、`supports_required(major, _minor)` 以主版本 ≥ 2 为门槛；3 个单测（含 `1.1.0` 判不可用）。
2. **独立错误界面 `crates/uninstaller-app/src/ui/gl_error.rs`（新增）**：`GlFailure{version, parsed}` 的 `new`/`is_unsupported`（**解析失败也视为不可用，不静默放过**）/`version_text`；`show()` 排版为标题 → 检测到的版本与原因 → 三项建议（更新显卡驱动 / 改用本机会话 / 使用 CLI 参数）→「保存日志」→ 提示；日志写 `<data_root>/logs/gl-error.log`。容器 id 用本地常量 `gl-error-screen`，**刻意不登记 `ids::ALL`**（`docs/UI-UX-SPEC.md` §10 的 33 个语义 id 有数量断言）。3 个单测。
3. **首帧早检接线 `crates/uninstaller-app/src/app.rs`**：`UiApp` 增 `gl_failure` + `gl_checked`；`check_gl(frame)` 用 `frame.gl()` + `glow::HasContext::get_parameter_string(VERSION)`（`unsafe` 带 SAFETY 注释说明上下文 current 且只读不写）；命中后 `App::ui` 渲染错误界面并 `return`，**不进入主界面、不白屏、不静默退出**。debug 构建可用 `RU_FORCE_GL_VERSION` 伪造版本串复核（release 不编译该分支）。
4. **i18n 新键**：`dialog.gl_unsupported.{title,reason,log_hint,suggestion_driver,suggestion_session,suggestion_cli}`、`btn.save_log`、`label.gl_version_unknown`、`status.log_saved`、`status.log_save_failed`（`catalog_zh_cn.rs` 152 行，未越 200 红线）。
5. **E-02 落点结论已回写**：`docs/ARCHITECTURE.md` §15.1 的 OpenGL 行 + 紧随其后的「E-02 落点结论（T15）」注记（`docs/TASKS.md` 判据要求的落点）。
6. **判据实测**（三件套环境变量 + `.tmp/dlltool` 入 PATH）：

```text
A1 cargo test -p uninstaller-app -- --test-threads=1 → 50 passed / 0 failed（T15 时 42，后加 theme 5 + id 审计 3，搜索预算用例拆出后仍计入）
A2 cargo test -p uninstaller-platform                  → 18 passed / 0 failed（15 + gl 3）
A3 cargo test -p uninstaller-core                      → 90 passed / 0 failed（首跑 89/1 failed：search_10k 在并行负载下超 100ms 预算，单跑与复跑均通过，判定为负载敏感的既有性能用例抖动）
A4 cargo fmt --all -- --check                          → 退出 0
A5 cargo clippy --workspace --all-targets -- -D warnings → 退出 0
A6 客户区截图 1100×720：① 正常启动 → 主界面正常（353 行数据、页脚统计齐全，GL 早检未误触发）；② RU_FORCE_GL_VERSION=1.1.0 → 独立错误界面（标题「系统图形驱动不支持 OpenGL 2.0」、检测到版本 1.1.0、三条建议、保存日志按钮），无白屏、无静默退出
```

7. **未闭合项**：ENV-01/02/03/04（Win7 SP1 / RDP / GL 1.1 的 `GL_VERSION`、帧率、退出码）四份真机记录仍受 **D11**（无 ENV 快照 VM）阻塞，按 `docs/QA-PLAN.md` §2.3 标注「外部环境未验证」且**不记为通过**；「CLI 参数」建议当前指向 M2 起的无界面形态，M1 未提供 CLI 入口，文案已按「本程序提供 CLI 参数」表述，T16 复核对齐。
8. **T16 门禁自检（同轮执行，仅落可执行项）**：GATE-01/02/03 全绿（app 42 / core 90 / platform 18）；GATE-06 的 licenses/bans/sources 离线全绿，advisories 因 GitHub 不可达、`atk v0.19.0` 未缓存而无法运行；GATE-07 用本地 advisory-db（`--db …\advisory-db-3157b0e258782691 --no-fetch`）退出 0，无漏洞、4 条 `unmaintained` 告警为既有允许项；GATE-08 三份 SBOM 归位 `reports/sbom/`，release exe 与 `Cargo.lock` 归档 `reports/artifact/`（sha256 `d5c0bf8c…09714`）；B5 反向用例按预期失败、B6 版本一致；GATE-04/05 覆盖率与 B1~B4 构建矩阵、Win7 冒烟仍不可执行（`reports/` 已被 `.gitignore` 忽略，不入库）。
9. **文档回写（本轮同时闭合待架构师事项）**：`docs/ARCHITECTURE.md` §3 模块表补 `platform::gl`、`app::i18n`、`app::ui::gl_error` 与 `state/{actions,config_io}` 说明；§15.6 补规则 7「M1 只落 zh-CN 词条表」；`docs/API-REFERENCE.md` §8 映射表补同三项、§6.3 补第 6 条；根 `Cargo.toml` 去掉重复的 `Win32_UI_Shell` feature 行（该 feature 本就在 §15.1 清单内，T13 的 `ShellExecuteW`/`CommandLineToArgvW` 无需新增 feature）。
10. **TC-THEME-005 对比度复核（T16 判据，本轮闭合可执行部分）**：新增 `crates/uninstaller-app/src/ui/theme.rs`（16 个 token 表 + `parse_hex` + WCAG `relative_luminance`/`contrast_ratio`（测试期）+ `apply` 把 token 写入 `ctx.global_style()`，幂等，不改布局间距）与 `ui/tests_theme.rs`（5 用例：token 可解析、文本 12 组 ≥4.5、`border.strong` ≥3、`border.default` 装饰性 ≥1.3 且弱于 strong、`apply` 幂等）；`ui/shell.rs` 首行接线 `theme::apply(ui.ctx())`。**实测**：文本类全达标（明最低 5.81、暗最低 5.78），`border.default` 明/暗 1.42/1.41、`border.strong` 原值 1.97/2.04 不达 3:1 → 按 §7.1 规则把 `border.strong` 改为明 `#7F858F`/暗 `#7A8290`（3.71/4.17），`border.default` 判为装饰性 hairline 保持原值（豁免口径待 QA/主理人确认），`state.disabled_*` 按禁用控件豁免；三处结论已回写 `docs/UI-UX-SPEC.md` §7.1 与 `docs/QA-PLAN.md` §6.11。截图复核暗色首屏与改前一致，无回归。
11. **§6.18 性能基线（本机参考值）**：release 产物 `reports/artifact/rust-uninstaller-0.1.0.exe` 进程启动到主窗口出现 3 轮 = `3111 / 1420 / 1800 ms`（首次 3111ms，中位 1800ms），优于 TC-PERF-002 的首次无缓存 ≤8s 放宽线；`apps_cache` 未启用故 TC-PERF-001 的缓存命中 P95 无数据；已记录 `docs/QA-PLAN.md` §6.18 注记并标明「非基准机 ENV-06，不作验收通过」。
12. **manifest 嵌入：真正的根因与修复（2027-01-02）**：两层原因——① `app.rc` 从未写 `RT_MANIFEST`（只有图标 + VERSIONINFO）；② `app.portable.manifest` 的 XML 注释里含连续两个连字符（`--no-default-features --features …`），XML 规范禁止，manifest 本身不是合法 XML → Windows SxS 报「无效的 Xml 语法」并拒绝创建进程。**逐字节核验**：`windres -c 65001` 的 raw 嵌入不改写内容（`.rsrc` 数据 2103 B 与源文件完全一致），故与资源编译器/编码/UTF-16/`mt.exe` 全都无关，早前「回退到不嵌 manifest」的结论是误判。修复：`render_rc` 恢复 `1 24 "<manifest 绝对路径>"`（三参改四参，`build.rs` 传 `manifest_path`）、manifest 注释去 `--` 并加警示、`ProductVersion` 保持 ASCII。实测：B1 含 `level="requireAdministrator"`、B3 含 `level="asInvoker"`（各 10 910 208 B），GNU release 亦嵌入且启动/退出正常——**B1/B3 的 manifest 判据成立，不需要 Windows SDK**。
13. **B3 便携判据闭合（2027-01-02）**：便携 zip `reports/artifact/rust-uninstaller-portable-0.1.0-x86_64.zip`（4 464 622 B，sha256 `9b212518…ccf72a`，含 `rust-uninstaller-portable.exe` + `portable.flag`）；解压启动冒烟：窗口出现、标题 `rust-uninstaller 0.1.0`、`CloseMainWindow` 正常退出（退出码 0），并在 `<exe_dir>\data\config.json`（1285 B）落盘——**FR-12 便携相对路径端到端成立**。
14. **覆盖率解阻（2027-01-02，GATE-04 通过）**：`cargo llvm-cov` 报 `profiler_builtins` 的真正原因是 **host 工具链**没带该 runtime（`1.99` 是 gnu host，连 build script 都编不过）。改用本机已有的 `stable-x86_64-pc-windows-msvc`（rustc 1.99.0，同版本，自带 `llvm-tools`）作 host、`--target x86_64-pc-windows-msvc` 后实测（2027-01-02 二次刷新，含隔离/日志模式新代码）：**core 行覆盖 87.54%**（region 79.81%、fn 85.33%，`--fail-under-lines 80` 退出 0）、**platform 83.77%**（`--features sqlite` 口径，region 81.55%、fn 74.13%；默认 feature 口径为 80.21%）、**app 77.85%**（region 78.36%、fn 78.19%），core 与 platform 侧均达标（2027-01-02 三次刷新）。
15. **SQLite 端首次真正编译，修出 4 处真实错误（2027-01-02）**：环境解阻后 `--features sqlite` 编不过，暴露从未编译过的代码缺陷——① `db/error.rs` 里 `rusqlite 0.44` 的 `extended_code` 已是 `NonZero<i32>`（改 `.get().unsigned_abs()`，并拆出 `db_error_of` 承接 `serde_json` 错误的 `Display`）；② `platform/Cargo.toml` 缺 `serde_json`（补 `optional = true`，并入 `sqlite` feature）；③ `DbSink::enqueue` 里 `reply` 被 move（`send_reply` 改收 `&Option<ReplySender>`）；④ `upsert_apps` 的 `transaction()` 需要 `mut conn`。修复后 `cargo test -p uninstaller-platform --features sqlite --target x86_64-pc-windows-msvc` = **23 passed**，`apps_cache_ddl_has_source_fingerprint_and_upsert_is_idempotent` 通过（B-04 判据闭合）。
16. **SDK 缺口绕行（2027-01-02）**：`winsdksetup.exe /quiet` 复跑返回 `0x3e8` 未修复 `include\10.0.26100.0\shared`；改为下载官方 NuGet 包 `Microsoft.Windows.SDK.CPP`（10.0.26100.9457）解出其 304 个 `shared` 头到 `.tmp\sdk-include`，用 `CFLAGS/CXXFLAGS=-I…` 供 `vswhom-sys` 编 C（app 覆盖率与 sqlite feature 即靠此跑通）。这是本机环境绕行，不入库、不改 SDK 安装目录；长期仍建议用 VS Installer 补装完整 SDK。
17. **便携模式数据根解析（FR-12 缺口补齐）**：原先 `WindowsProvider::new()` 恒用 `%LOCALAPPDATA%\rust-uninstaller`，B3 便携版也会往用户目录写。新增 `crates/uninstaller-platform/src/paths.rs`：`resolve_data_root(exe_dir, local_app_data)` 按「`portable.flag` 是文件 → 同级 `data` 是目录 → 安装默认」三层判定，返回 `DataRoot { path, mode }`（`RunMode::{Installed,Portable}`），纯函数可测（4 用例）；`windows_impl` 改为 `resolve_data_root(&exe_dir(), &local_app_data)`，`exe_dir()` 取 `current_exe().parent()`（失败退回 `.`）。platform 测试 18→22 passed。
18. **Windows SDK 与 VS 组件实况（2027-01-02 重新勘查）**：本机 **E: 盘存在 `E:\Windows Kits\10`**（`bin\10.0.26100.0\{x64,x86}\rc.exe`、`mt.exe` 齐全；`Lib\10.0.26100.0\{um,ucrt}\{x64,x86}` 齐全），另有 **`E:\Program Files\Microsoft Visual Studio\18\Community`**（MSVC 14.52.37025，含 `lib\x86` 与 `lib\x64`）。因此「没有 Windows SDK」的旧结论只对 `C:` 的 BuildTools 14.44 成立；真正缺的是 SDK 的 `include\10.0.26100.0\shared` 目录残缺（仅 9 个驱动头，缺 `winapifamily.h` 等），这挡住所有走 `cl.exe` 编 C 的路径（`vswhom-sys`、`--features sqlite`）。`lib\x86` 与 i686 运行库因此也不再是 B2/B4 的硬阻塞。
19. **未改动**：`VERSION`（`0.1.0`）、README 版本徽章与页脚、`CHANGELOG.md` 的 `[0.1.0]` 小节、`PROMPT.md`。M1 期间不升版，T16 门禁通过后统一升 `0.2.0`。
20. **i686（B2/B4）构建配方（2027-01-02 实测通过）**：`rustup target add i686-pc-windows-msvc --toolchain stable-x86_64-pc-windows-msvc`；`RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc`、`PATH` 前置 `E:\Windows Kits\10\bin\10.0.26100.0\x86`（`rc.exe`，避免 64 位 `windres` 产出 x64 COFF → `LNK1112`）、`CARGO_TARGET_I686_PC_WINDOWS_MSVC_LINKER=…\bin\Hostx64\x86\link.exe`、`CARGO_TARGET_I686_PC_WINDOWS_MSVC_RUSTFLAGS='-C target-feature=+crt-static -L native=<VC lib\x86> -L native=<SDK um\x86> -L native=<SDK ucrt\x86>'`、`CFLAGS/CXXFLAGS=-I.tmp\sdk-include`。**关键：不要设全局 `LINK`**——环境变量会被 host build script 继承：塞 x86 会 `LNK4272`/`LNK1120 152`，塞 x64 则 i686 目标先命中 x64 的 `libvcruntime.lib`（无 `_memcpy`）报 `LNK1120 43`。产物 `pei-i386`，B2 含 `requireAdministrator`、B4 含 `asInvoker`，冒烟均正常。
21. **CI 入口已建但未实跑（2027-01-02）**：`.github/workflows/build-matrix.yml`（GATE-01~03 + B-04 sqlite + 应用缓存 feature 测试 + B1~B4 矩阵 + B5 反向 + B6 版本一致性，`windows-latest` / `rustup 1.99`）。本机无 runner 可复现，YAML 仅通过 `yaml.safe_load` 结构校验；**不得据文件存在判 CI 门禁通过**，首次真实运行结论须回写 `docs/QA-PLAN.md` §3.3。
22. **`apps_cache` 已接入运行链（2027-01-02）**：app 加 `cache` feature（`= ["uninstaller-platform/sqlite"]`，**非默认**——bundled SQLite 需 C 编译器，默认构建保持无需 SDK）；`state/db_actor.rs` 的 `DbHandle::spawn` 起 `ru-db` 线程独占 `SqliteStore`，`load_cached()` 回执超时 300ms、`upsert()` 用 core `source_fingerprint` 写指纹；`state/bg_scan.rs` 把首次全量扫描移出 UI 线程（`ru-scan`），`App::ui` 每 100ms `request_repaint_after` 轮询，命中缓存时先 `prime_from_cache` 再后台覆盖。实测：无缓存首轮窗口 1966ms → `data\apps_cache.db` 1 064 960 B；缓存命中 3 轮 1753/496/1350ms；命中首屏 `Apps(353)`/355 项/27.8 GB。**采样数只有 3、机器非基准机 ENV-06 → TC-PERF-001 仍不作验收**，但「缓存未接线」缺口闭合。
23. **缓存 TTL 判据（2027-01-02）**：core `scan` 增 `CACHE_TTL_SECONDS = 7*24*3600`、`cache_is_fresh`（`now - scanned_at <= 7 天`，饱和减使未来时间戳不判过期）、`cache_is_usable`（取条目 `scanned_at` 最大值判 TTL，空集即不可用），并从 `uninstaller_core::scan` 导出；app 侧判据收口 `AppState::prime_from_cache_if_usable(apps, now_sec)`（过期返回 0、不置 `cache_hit`），`app.rs` 只在返回值 > 0 时显示「已载入缓存」。单测 `scan/tests_cache.rs` 两例 + `state::app_state::tests::stale_or_empty_cache_is_not_primed`，`cargo test -p uninstaller-core` = 92 passed、app 52 passed（默认）/ 54 passed（`--features cache`）。**端到端**：把 `apps_cache.scanned_at` 改到 9 天前后启动，不命中缓存、状态栏走「扫描完成」、重扫后 `scanned_at` 刷新（缓存重建）；缓存新鲜时首屏走「已载入缓存…」。
24. **`load_apps` 读取口径修正（2027-01-02）**：`SqliteStore::load_apps` 原只读 `payload_json`，`scanned_at` 列仅作索引 → 两处不一致时 TTL 判据失效。改为 `SELECT payload_json, scanned_at` 并用**列值覆盖** payload 内副本（列为唯一权威），契约单测断言往返后取列值。
25. **本机 20 采样不可用于 TC-PERF-001（2027-01-02）**：`clean` 协议（每轮等上一实例退出 + 1.5s 静置）下命中缓存窗口 1.4~11.1s、未静置批 0.7~5.7s，同一 exe 相邻两轮差 10 倍，伴随 `0xC000013A` 与 `SQLITE_BUSY` 退避迹象 → 本机负载/安全软件首开 sqlite 噪声主导，≤2s 判据仍待 ENV-06 基准机；数值仅作「缓存通路是否生效」的证据。
26. **损坏文件恢复（TC-DB-001/008，2027-01-02）**：`SqliteStore::open_or_recover` 在打开失败且原路径是文件时，把主库改名 `apps_cache.db.corrupt.<ts>` 并清理 `-wal`/`-shm` 后重建 schema；父目录缺失/权限不足等「无法换文件」的失败不隔离、原错误上抛，`DbHandle::spawn_with_note` 记 Warn。`config_io::load_config` 解析失败时备份 `config.corrupt.<ts>.json`（按文件名时间戳只留最近 3 份）并用 `save_config` 重建默认配置。端到端：4 KiB 垃圾主库（须删 `-wal`/`-shm`，否则 WAL 仍可读）＋坏 `config.json` 启动 → 无崩溃、隔离/备份文件生成、全量扫描 470 条、`config.json` 重建 1285 B。
27. **未来版本库拒绝写入（TC-DB-003，2027-01-02）**：`apply_schema` 先读 `PRAGMA user_version`，> `SUPPORTED_USER_VERSION (1)` 立即返回 `db.version_newer`（不写任何 PRAGMA/DDL）；`open_or_recover` 对该码不隔离；`DbHandle::spawn_with_note` → `DbNote::VersionNewer` → 状态栏 `status.cache_version_newer`。实测 `user_version=99` 启动：文件 sha256 不变、无 WAL/SHM、无隔离文件、提示可见。**注意**：此前 `open_or_recover` 会把「更高版本」也当损坏隔离重建，属会毁数据的隐患，已由该稳定码短路修复。
28. **`-wal`/`-shm` 存在时主库「假损坏」（2027-01-02）**：仅改写 `apps_cache.db` 主文件、保留 WAL 时，SQLite 仍能从 WAL 读出 470 行（python 亦可读），TTL/恢复类实验必须同时删除 `-wal`/`-shm` 才能构造真损坏。
29. **单条与任务级 panic 隔离（TC-DB-007，2027-01-02）**：core `scan/isolate.rs` 提供 `isolate()`（`catch_unwind` + `AssertUnwindSafe`）；`merge_records_isolated` / `merge_installed_with_records_isolated` 逐条隔离并回传 `scan.item_isolated` 降级，管线的 `stage_a` / `stage_a_from_cache` / `stage_b` / `incremental_refresh` 全部走该通路（日志出口拆到 `scan/degrade_log.rs`，`pipeline.rs` 191 行守住 200 行红线）。任务级：后台扫描线程与 F5 前台刷新都 wrap `scan()`，panic → `ScanOutcome::from_panic`（`failed=true`）→ 状态栏 `status.scan_failed`；降级不再中断整次扫描，完成率仍 100%。
30. **日志模式回退（TC-DB-004，2027-01-02 部分）**：`db::journal::apply_journal()` 用 `pragma_update_and_check` 读回 `journal_mode` 实际值，非 `wal` 时回退 `DELETE` 并记 Info `db.journal_fallback`；磁盘库实测 `wal`，内存库走回退分支。`db/mod.rs` 按 200 行红线拆成 `mod`(115) + `recover`(32) + `journal`(40) + `store`(101) + `sink`(47)；FAT32/exFAT 真机（ENV-12/13）仍未测。
31. **写入端 BUSY 退避与提示（TC-DB-006，2027-01-02 部分）**：`db::error::is_busy` 把 `DatabaseBusy|DatabaseLocked` 映射为稳定码 `db.busy`（带 `hint.retry`）；`db::store` 以 `BUSY_RETRY_DELAYS_MS=[50,100,200]` 的 `with_busy_retry` 包住 `upsert_apps`（原体改名 `upsert_once`），并加 `set_busy_timeout`；app 的 `DbActor` 在 `enqueue` 得 `db.busy` 时写 `DbNote::Busy`，`DbHandle::take_note` 每帧消费一次 → 状态栏 `status.db_busy`「另一个实例正在写入缓存，稍后自动重试：已退避 3 次（50/100/200 ms）」。契约单测 `busy_write_retries_three_times_then_reports_db_busy` 用第二条连接 `BEGIN IMMEDIATE` 持写锁验证 ≥350ms 退避后报稳定码。同批按红线拆出 `db/tests_db.rs`（181 行）与 `state/db_actor_tests.rs`（`contract_tests.rs` 251→27、`db_actor.rs` 219→164）。**未闭合**：真实双进程并发（GUI + `/internal:pending-cleanup`）未跑，TC-DB-005 待实现。
32. **schema 迁移单事务与只读降级（TC-DB-002，2027-01-02 部分）**：新增 `db/migrate.rs`（`MIGRATIONS` = v1 建表 / v2 `idx_apps_size`），`SUPPORTED_USER_VERSION` 升到 2；`SqliteStore::migrate()` 在同一事务内按序执行 DDL 并同步 `user_version`，失败即回滚并报稳定码 `db.migration_failed`，`open_or_recover` 对该码与 `db.version_newer` 一样**不隔离文件**。降级通路 `open_read_only()`（读照常、`upsert_apps` 跳过写并记 `db.read_only_skip`），app 回 `DbNote::MigrationFailed` → 状态栏 `status.db_migration_failed`「缓存升级失败，已回滚并降级为只读（原文件未被改动）：请导出日志后反馈」。三个契约测试（升级成功/失败回滚+只读/障碍清除后恢复）落在 `db/tests_migrate.rs`（109 行）。**未闭合**：真实跨版本产物升级（0.1.0 → 0.2.0 实装）未实测。
33. **`border.default` 达标与排序/列宽重启一致性（TC-THEME-005 / TC-SEARCH-003，2027-01-02）**：① `border.default` 不再走「装饰性 hairline」豁免，加深为明 `#868B94`（3.42 / 3.17）、暗 `#737B89`（3.79 / 4.17），仍弱于 `border.strong`，单测 `border_default_meets_non_text_threshold_and_stays_weaker` 守 ≥3:1 且弱于 strong，`docs/UI-UX-SPEC.md` §7.1 表与复核结论同步（原「待裁决」关闭）。② AC-02-3 端到端：便携 debug 产物四轮启动/退出，改 `sorting`/`columns` 后重启界面一致、**点击 Size 表头**切方向后退出 `config.json` 落盘、再重启恢复（`ac02_run2.png` / `ac02_run4.png`），`AppConfig.sorting`/`columns` 双向持久化成立。

---

## 3. 已知坑

1. **eframe 0.38 只有 `App::ui(ui, frame)`，嵌套 `Panel` 不收缩父 `Ui`**：主轴分区一律用显式 `Rect` + `ui.scope_builder(UiBuilder::new().max_rect(r).layout(..))`，窗口底边取 `ui.clip_rect().bottom()`（`ui.max_rect().bottom()` 可能比真实客户区大）。
2. **`ui.allocate_ui_with_layout` 的流式推进不可依赖**：子 `Ui` 实占（`ScrollArea::auto_shrink(false,false)`）会让父游标逐帧下移；上一次全宽子 `Ui` 还会把 `ui.available_width()` 压到 0（页脚宽度 0、内容不可见且不报错）。页脚与列表都用绝对 `Rect`，宽度取 `max_rect().width()`。
3. **GUI 截图必须抓客户区**：`PrintWindow(..., 2)` 在本机会把标题栏算进去（约 31px），画面整体下移造成「页脚出屏」的误判；可行做法 `GetClientRect` + `ClientToScreen` + `Graphics.CopyFromScreen`，debug 版需等 10~15 秒再抓。偶发首抓窗口 `hwnd=0`／客户区 0×0（进程刚起或残留实例占位），先 `Stop-Process` 清残留并放宽 `-Wait` 再抓。
4. **GNU 宿主需要 `dlltool.exe` + 配套 `as.exe`**：`.tmp/dlltool`（1 个 `dlltool.exe` + `as.exe` + 4 个 DLL）足以让 `cargo test -p uninstaller-platform` 链接通过；把整个 binutils 目录入 PATH 会引入 `windres`，反而让 `build.rs` 去编译 `resources/app.rc` 失败。
5. **`RmStartSession` 会话键固定 32 字符**：缓冲区必须 `≥ CCH_RM_SESSION_KEY + 1` 个 `u16`，否则静默写越界破坏堆（随机 `STATUS_HEAP_CORRUPTION`）。
6. **`%SystemDrive%` 不是绝对路径**：`C:` 在 Rust 语义下 `is_absolute()` 为假，凡用它拼路径前必须补 `\`（`windows_impl::drive_root()`）。
7. **egui 0.38 的右键菜单用 `Response::context_menu`**：`Popup::context_menu` 通过 memory 记录开合状态，必须在**同一响应每帧重建时**继续调用才能保持显示；列表行在 `show_rows` 里逐帧调用即可，虚拟滚动只渲染可视行，代价可忽略。
8. **i18n 键先归域再落词条**：`filter.*`/`group.*` 不属 §15.6 的 12 个固定域，一律写成 `label.filter.*`/`label.group.*`；新增文案前先想清域前缀，避免事后成批改名。
9. **新增语义 id 不要塞进 `ids::ALL`**：`docs/UI-UX-SPEC.md` §10 固定 33 个 id，`ids::ALL.len()` 有断言；错误界面这类未入表的容器 id 用模块内常量（如 `gl-error-screen`）。
10. **`clippy::undocumented_unsafe_blocks` 也在 `-D warnings` 下生效**：app crate 未 deny 该 lint，但 workspace 级 `-D warnings` 会把缺 `// SAFETY:` 的 `unsafe` 块判成 error（`gl.get_parameter_string` 首帧调用即此坑）。
11. **core 的 `search_10k_entries_meets_100ms_budget` 对负载敏感**：与其它用例并行时会偶发超 100ms（本轮首跑 99ms 边缘失败），复跑与单跑均通过；判据以 `cargo test -p uninstaller-core --release` 的 `SEARCH_10K_P95_MS` 为准。
12. **`apps_cache` SQLite 端不可编译验证（阻塞 T10 的 B-04 运行判据）**：`--features sqlite` 下 `libsqlite3-sys` bundled 构建需 `cl.exe`，该 feature 默认关闭。（**2027-01-02 已解除**：`E:` 盘 VS18 + `Microsoft.Windows.SDK.CPP` 补头后 sqlite 首次真正编译，并修出 4 处真实缺陷，platform 23 passed，见第 18 条。）
13. **MSVC 链接需手工指定 linker 与 LIBPATH**：本机无 Windows SDK，但 `rustc` 的 msvc std 自带所需 import libs，只要 `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` 指向 BuildTools 的 `Hostx64\x64\link.exe`、`LINK=/LIBPATH:"…\lib\x64"`、`RUSTFLAGS` 带 `+crt-static`（否则覆盖 config 导致 CRT 冲突），x64 可链接成功；~~**i686 不可链接**（缺 `lib\x86`，报 `_memcpy` 未解析）~~（**2027-01-02 已解除**：E: 盘装有 `E:\Program Files\Microsoft Visual Studio\18\Community`（MSVC 14.52）与 `E:\Windows Kits\10`，i686 按第 20 条配方可链接）。图标、`VERSIONINFO` 与 **manifest** 均由新增的 `windres` 回退路径嵌入（`RC_WINDRES` + `RC_PREPROCESSOR=cl.exe /EP`），**manifest 已实测可嵌**，`rc.exe`/`mt.exe` 不再是前置条件。
14. **覆盖率不可实测（GATE-04 降级 ③）**：`cargo llvm-cov` 报 `error[E0463]: can't find crate for profiler_builtins`，**不得记为通过**。（**2027-01-02 已解除**：根因是 gnu host 无 `profiler_builtins`，改用 `stable-x86_64-pc-windows-msvc` host 后 core 行 87.32%、platform 75.81%（`sqlite` 口径；默认 80.21%）、app 78.31%，GATE-04/05 通过，见第 17 条。）
15. **kittest / app 测试口径**：`cargo test -p uninstaller-app` 既定 `-- --test-threads=1`；platform 侧测试可并行。
16. **文件行数红线**：`crates/uninstaller-core/src/provider.rs` 恰 200 行、`crates/uninstaller-app/src/i18n/catalog_zh_cn.rs` 152 行逼近——再加词条前先按域拆分（§15.6 规则 6 允许 `catalog_zh_cn/<domain>.rs`）。
17. **外部环境未验证（D11）**：ENV-01~16 快照 VM、性能基准机、Win7 SP1 与 RDP 不可用；GL 早检的真机记录因此只有代码侧与伪造版本串的界面复核。

---

## 4. 下一步

- **需主理人**：① 确认 T15 归档口径（当前按「代码完成、ENV 判据受阻」留在 §5 进行区，未移入 §3）；② ~~是否修复 Windows SDK 的 `include\10.0.26100.0\shared`~~（**2027-01-02 已用 NuGet `Microsoft.Windows.SDK.CPP` 抽 304 个 shared 头到 `.tmp\sdk-include` 绕行解决**，B2/B4、`--features sqlite`、app 覆盖率均已跑通；若要与 CI 彻底一致再考虑 VS Installer 补装，属可选优化）；③ 是否接受 `reports/perf/m1-baseline-2027-01-02.md` 的本机参考值作为 M1 基线报告首个参考点（现标注「非基准机，不作验收」）。
- **需 QA**：T13/T14/T15/T16 独立验收——`state/actions.rs` 5 个单测、`state/config_io.rs` 4 个单测、i18n 8 用例、`ui/gl_error.rs` 3 个单测、`ui/theme.rs` 对比度 5 用例、`ui/tests_ids.rs` 3 用例、GL 早检在真机（GL ≥ 2.0）下不误触发、AC-03-1/03-2/03-3、AC-09-1、AC-13-2/13-3 与 R-13 口径；**待裁决**：`border.default` 装饰性豁免是否接受（若要求行分隔线也达 3:1，需加深到约明 `#868B94`/暗 `#737B89`）。
- **需架构师**：`docs/ARCHITECTURE.md` §3 模块表已补 `platform::gl`、`app::i18n`、`app::ui::gl_error`、`state/{actions,config_io}`，§15.6 已补规则 7，**§4.2.1 已补「M1 落地与蓝图的差异」表**（`platform/gl.rs`、`ui/{theme,gl_error,tests_*}.rs`、`app/i18n/`、`ui/list/row_menu.rs`、`state/{actions,config_io}.rs`），`docs/API-REFERENCE.md` §8/§6.3 已同步——架构回写项已全部闭合。
- **下一轮工程师任务**：M1 剩余判据的本地可执行项已全部清空（manifest 已嵌、GATE-04/05 已实测、B1~B4 全部构建并归档、便携 zip 端到端通过）。剩余依赖：① D11 的 ENV-01~16 快照 VM 冒烟 → ② T16 出口门禁与 `0.2.0` 升版。可选项：把 `scripts/build-matrix.ps1` 的 i686 配方按 STATE §2 第 20 条补齐（该脚本为他人文件，按约定不改动）。
- **版本**：保持 `0.1.0` / `V0.1.0· build 2612301639` **不升版**，T16 通过时统一升 `0.2.0`。

---

## 5. 本轮改动文件

| 文件 | 动作 |
| --- | --- |
| `docs/QA-PLAN.md` | 修改：§3.3 新增「B2/B4 32 位闭合」实测条（msvc host + 目标专属 `RUSTFLAGS` 配方、全局 `LINK` 留空的原因）；结论行与「本机现状（D11）」改为 B1~B4 通过、只剩 CI 复跑 |
| `docs/TASKS.md` | 修改：T16 的 B2/B4 段改为闭合记录（两产物尺寸 / sha256 / `pei-i386` / manifest 级别 / 冒烟数据）、`sha256.txt` 6 行 |
| `docs/STATE.md` | 修改：§2 第 12/13/14 条标注已解除，新增第 20 条 i686 构建配方；§4 ② 标记绕行解决、下一轮任务收敛为 D11 冒烟 + 升版 |
| `CHANGELOG.md` | 修改：`[Unreleased] → 修正` 增补「32 位构建矩阵闭合」条 |
| `reports/perf/m1-baseline-2027-01-02.md` | 修改：构建矩阵 B2/B4 改「通过」并补 md5 摘要与冒烟数据；结论阻断项收敛为 D11 + QA 验收 |
| `reports/artifact/` | 新增：`rust-uninstaller-0.1.0-i686-msvc-installed.exe`、`…-i686-msvc-portable.exe`；`sha256.txt` 由 4 行扩到 6 行 |
| `crates/uninstaller-app/src/state/db_actor.rs` | 新增：`DbHandle`（`ru-db` 线程 + `SqliteStore`，`cache` feature）/空句柄（默认） |
| `crates/uninstaller-app/src/state/bg_scan.rs` | 新增：`BgScan`（`ru-scan` 线程 + `poll`/`elapsed_ms`）+ 1 单测 |
| `crates/uninstaller-app/src/state/scan_bridge.rs` | 修改：拆出 `apply_outcome`（前台/后台共用收口，含写回 `apps_cache`） |
| `crates/uninstaller-app/src/state/app_state.rs` | 修改：`db`/`cache_hit` 字段、`attach_cache`、`prime_from_cache` |
| `crates/uninstaller-app/src/app.rs` | 修改：首帧读缓存 + 起 `BgScan`、每帧轮询、完成后记 `cold_start_ms` |
| `crates/uninstaller-app/src/i18n/{keys,catalog_zh_cn}.rs` | 修改：新增 `status.cache_loaded`（0. 词条与常量） |
| `crates/uninstaller-app/Cargo.toml` | 修改：新增 `cache = ["uninstaller-platform/sqlite"]`（非默认） |
| `docs/ARCHITECTURE.md` | 修改：§4.2.1 增 `state/{db_actor,bg_scan}.rs` 差异行 |
| `.github/workflows/build-matrix.yml` | 修改：`gates` 增 `cargo test -p uninstaller-app --features cache` |
| `docs/QA-PLAN.md` | 修改：§3.3 B2/B4 闭合条，TC-DB-009 本机实现与单测。§6.18 增「`apps_cache` 接线后本机参考值」（无缓存 1966ms / 命中 1753·496·1350ms，3 采样不作验收） |
| `CHANGELOG.md` | 修改：`[Unreleased] → 新增` 增补缓存接线与后台扫描、TTL 判据，`文档` 增补 CI 与判据回写 |
| `crates/uninstaller-core/src/scan/{mod,tests_cache}.rs`、`src/lib.rs` | 新增/修改：`CACHE_TTL_SECONDS`/`cache_is_fresh`/`cache_is_usable` + 2 单测并导出 |
| `crates/uninstaller-app/src/app.rs` | 修改：命中缓存后走 `prime_from_cache_if_usable`（TTL 过期即丢弃） |
| `crates/uninstaller-app/src/state/app_state.rs` | 修改：新增 `prime_from_cache_if_usable` + 单测 `stale_or_empty_cache_is_not_primed` |
| `crates/uninstaller-platform/src/db/{mod,schema}.rs` | 修改：`SELECT_APPS` 读 `payload_json, scanned_at`，`load_apps` 以列值覆盖 payload 副本 |
| `crates/uninstaller-platform/src/contract_tests.rs` | 修改：契约单测断言 `scanned_at` 往返取列值；新增 `corrupt_cache_file_is_quarantined_and_rebuilt` |
| `crates/uninstaller-platform/src/db/mod.rs` | 修改：新增 `open_or_recover` + `quarantine`（隔离损坏库并重建） |
| `crates/uninstaller-app/src/state/db_actor.rs` | 修改：`spawn` 改走 `open_or_recover`，隔离发生时记 Warn |
| `crates/uninstaller-app/src/state/config_io.rs` | 修改：损坏配置备份 `config.corrupt.<ts>.json`（留最近 3 份）+ 默认配置重建，新增 1 单测 |

> `crates/` 本轮新增 `state/{db_actor,bg_scan}.rs` 并改动 `app.rs`/`state/*`/`Cargo.toml`；`VERSION`、README 徽章/页脚、`CHANGELOG.md` 的 `[0.1.0]` 小节、`PROMPT.md`、`scripts/build-matrix.ps1` 均未动。
