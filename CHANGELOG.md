# 更新日志

本文件记录 rust-uninstaller 的全部重要变更。

格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循语义化版本（`MAJOR.MINOR.PATCH`），条目以 `type` 化动词开头（新增 / 变更 / 修正 / 移除 / 安全 / 文档 / 构建）。

版本号的唯一来源是仓库根 `VERSION`；README 版本徽章、页脚与本文件必须与其保持一致。
应用内展示格式为 `V<MAJOR.MINOR.PATCH>· build <yymmddhhmm>`（build 号为构建时间戳，不写入 `VERSION`）。

---

## [Unreleased]

### 新增

- 新增语义 id 登记表审计 `crates/uninstaller-app/src/ui/tests_ids.rs`（QG-06）：`ids::ALL` 33 项唯一且与 §10 一致、`M1_IMPLEMENTED` 为 `ALL` 子集、`M1_IMPLEMENTED` 的每个 id 在 `src/ui` 渲染代码中真实出现（字面量或 `ids::常量` 双通道）。
- 新增主题 token 与对比度复核 `crates/uninstaller-app/src/ui/theme.rs`（T16 的 TC-THEME-005）：16 个 token 表（明/暗两套，值与 `docs/UI-UX-SPEC.md` §7.1 对齐）、`parse_hex`、WCAG `relative_luminance`/`contrast_ratio`（测试期）与 `apply`（把 token 写入 `ctx.global_style()`，幂等、不改布局间距），`ui/shell.rs` 首行接线；单测 `ui/tests_theme.rs` 5 个用例守卫阈值（文本 ≥4.5、`border.strong` ≥3、`border.default` 装饰性 ≥1.3）。复核结论：文本 12 组全达标；`border.strong` 由 `#B4B9C1`/`#4A525E` 加深为 `#7F858F`/`#7A8290` 以达 3:1，`border.default` 判为装饰性 hairline。
- 新增 OpenGL 能力探测 `crates/uninstaller-platform/src/gl.rs`（T15）：`parse_gl_version(raw)` 从 `glGetString(GL_VERSION)` 原文（如 `4.6.0 NVIDIA 512.15`）取 `(major, minor)`，`supports_required(major, minor)` 以 `MIN_MAJOR = 2` 为门槛；带 3 个单测（含 `1.1.0` 判为不可用）。
- 新增渲染不可用独立错误界面 `crates/uninstaller-app/src/ui/gl_error.rs`（T15，`docs/UI-UX-SPEC.md` §5.1）：`GlFailure`（原始版本串 + 解析结果，解析失败也视为不可用、不静默放过）与 `show()` 渲染标题、检测到的版本、三项建议（更新显卡驱动 / 改用本机会话 / 使用 CLI 参数）与「保存日志」按钮，日志写 `<data_root>/logs/gl-error.log`；带 3 个单测（1.1 不可用 / 4.6 可用、版本取不到视为不可用、日志落盘并回提示路径）。
- 新增 app 首帧 GL 早检 `UiApp::check_gl`（T15）：命中后窗口独占错误界面、不进入主界面（无白屏、无静默退出）；debug 构建可用环境变量 `RU_FORCE_GL_VERSION` 伪造版本串以复核错误界面。
- 新增 i18n 词条 `dialog.gl_unsupported.{title,reason,log_hint,suggestion_driver,suggestion_session,suggestion_cli}`、`btn.save_log`、`label.gl_version_unknown`、`status.log_saved`、`status.log_save_failed`（T15）。
- 新增界面文案基线 `crates/uninstaller-app/src/i18n/`（T14）：`mod.rs` 的 `t()`/`tf()`（`{0}`/`{1}` 位置占位符）与回退链（自身 → `zh-CN`；命中非首选语言记 Debug，整链缺失显示键名并记 Warn）、`keys.rs` 键常量登记、`catalog_zh_cn.rs` 简中词条表、`tests.rs` 的 7 个用例（键域合规、词条完整性、占位符替换、回退、`src/ui/**` 无硬编码中文的源码扫描）；键结构 `<域>.<对象>.<动作或状态>`、域前缀限定 `docs/ARCHITECTURE.md` §15.6 的 12 个固定域。
- 新增列表行右键菜单 `crates/uninstaller-app/src/ui/list/row_menu.rs`（T13 收尾）：四项跳转与详情面板按钮、Ctrl+R/E/W/G 共用 `state::actions::Jump`，只读模式按 AC-13-2 只置灰注册表项并给原因 tooltip。
- 新增 app 层 kittest 用例 `detail_fields_match_data_source_and_mark_estimated_size`（AC-03-3）：`app-version` 等于数据源版本、发布者与安装路径真实渲染、估算大小带 `≈` 标记。
- 新增 `state/config_io.rs` 用例 `invalid_language_falls_back_to_zh_cn_with_hint`（AC-09-1）：写入 `{"language":"zh-cn"}` 后加载应回 `Language::ZhCn` 并给出回退提示。
- 新增平台跳转层 `crates/uninstaller-platform/src/shell.rs`（T13）：`open_url`（仅 `http`/`https`）、`open_folder`（资源管理器定位）、`open_registry`（`regedit.exe` + `Computer\` 前缀）、`relaunch_elevated`（`ShellExecuteW` 的 `runas`），全部经 `ShellExecuteW` 且不拼 `cmd /c`；失败码映射沿用 `op.access_denied`/`op.not_found`/`runas` 取消 → `op.cancelled`；纯逻辑（URL 方案校验、注册表显示路径、Google 查询串编码）独立成函数并带 3 个单测。
- 新增应用动作判定层 `crates/uninstaller-app/src/state/actions.rs`（T13）：`Jump{Registry,Folder,Website,Google}` + `resolve`（只读拦截 / 缺数据 / URL 校验）+ `execute`（失败降级为复制来源键·路径·链接）+ `run`（状态栏反馈 + 剪贴板），详情面板按钮与 Ctrl+R/E/W/G 共用同一枚举；带 5 个单测。
- 新增应用配置落盘 `crates/uninstaller-app/src/state/config_io.rs`（T13）：`<data_root>/config.json` 读取复用 core `parse_config_json`（默认值 + patch 合并、schema 校验、枚举回退），写入用「临时文件 + rename」；文件缺失静默用默认值、解析失败回退默认并提示稳定错误码；`UiApp::on_exit` 先 `view.persist_into(&mut config)` 再落盘，收口 AC-02-3「排序字段/方向/列宽重启后保持」；带 3 个单测。
- 详情面板单选态新增四项跳转按钮（只读模式下注册表按钮置灰并给出原因）；`permission-banner` 接上 `startup-elevation-flow` 提权入口（`runas` 重启成功即退出本实例，用户取消 UAC 只写状态栏与 `tracing::warn!`，不弹模态、不循环提权，D5 方案 A / AC-13-3）。
- 实现 `uninstaller-platform` 的 Windows 应用数据源（T09）：三视图卸载键枚举（`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall`、`HKLM\SOFTWARE\WOW6432Node\...\Uninstall`、`HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall`，以 `KEY_READ | KEY_WOW64_64KEY` / `KEY_WOW64_32KEY` 显式隔离 WOW64 重定向），读取 `DisplayName`/`Publisher`/`DisplayVersion`/`UninstallString`/`QuietUninstallString`/`ModifyPath`/`InstallLocation`/`InstallDate`/`ProductCode`/`URLInfoAbout`/`URLUpdateInfo`/`URLHelpLink` 与 `SystemComponent`/`NoRemove`/`NoModify`/`WindowsInstaller`/`EstimatedSize`，逐条标注来源视图标签；损坏键与不可读字段只记 `scan.source_degraded` 降级不中断扫描（AC-01-4）。MSI 产品用 `MsiEnumProductsW` + `MsiGetProductInfoW` 枚举、不可用时返回带降级原因的空结果；Store 包按 `StoreScanOutcome` 返回（WinRT `RoInitialize`/`RoUninitialize` 配对，`REGDB_E_CLASSNOTREG` 记 `unsupported`，其它记 `degraded`，遵循 Q-04「维持仅 Store Apps」）。
- 新增 `uninstaller-app` 的 egui 应用骨架与列表 UI（T12）：`ui/shell.rs` 按 `docs/UI-UX-SPEC.md` §2 排布菜单栏 → `permission-banner` → `toolbar-container` → 左列（`filter-bar` → `sort-header` → `app-list` → 页脚 `group-switcher` + 统计 + `app-version-footer`）+ 右 `app-detail-panel`，分区一律显式 `Rect` + `scope_builder`；`ui/widgets/virtual_list.rs` 以 `show_rows` 虚拟滚动（行高 40）；`ui/toolbar.rs`（搜索框 + 分组/排序 ComboBox + 卸载/强制删除/刷新）、`ui/filter_bar.rs`（三态筛选 + 已选计数 + 搜索呈现 ms）、`ui/list/columns.rs`（四列表头点击排序与分界拖动）、`ui/detail_panel.rs`（0/1/多选三态、`app-version`、`app-source-key`）、`ui/ids.rs`（`docs/UI-UX-SPEC.md` §10 的 33 个语义 id 全量 + `ALL`/`M1_IMPLEMENTED`）、`ui/fonts.rs`（`Deng.ttf` + `seguisym.ttf` 回退）；快捷键 F5/Esc/Ctrl+F/Ctrl+A
- 新增 app 层 kittest 用例 `crates/uninstaller-app/src/ui/tests_ui.rs`（7 个查询型断言，`HARNESS_LOCK` 串行化）：`cargo test -p uninstaller-app -- --test-threads=1` 实测 **22 passed / 0 failed**。
- 实现 `IconProvider`：图标缓存目录取 `data_root.join("icons")`（不硬编码系统路径），`.png`/`.ico` 经 `image` 解码缩放，其余走 `ExtractIconExW`/`SHGetFileInfoW` 并经 `GetIconInfo` + `GetObjectW` + `GetDIBits` 转 RGBA8；失败记 `scan.icon_failed` 并返回 `None`。
- 按 ADR-010 把 `capabilities()` 改为运行时探测（不比较 Windows 版本号字符串）：卸载键可读、MSI 枚举可用、Store 激活、`StartupApproved` 键存在、ETW `StartTraceW`+`ControlTraceW(STOP)`、任务计划 COM 连接、Restart Manager 会话、Job Object `KILL_ON_JOB_CLOSE`、`GetDpiForWindow` 导出存在、当前进程提权共 12 项逐项置位。
- 新增 core 侧 L2 契约共享断言 `crates/uninstaller-core/src/provider/contract_tests.rs`（`assert_app_source_contract` / `assert_icon_provider_contract` / `assert_icon_data_contract` / `assert_platform_contract` / `assert_group_contract`），core 用 `FakePlatformProvider` 跑通同一套断言；platform 侧 `crates/uninstaller-platform/src/contract_tests.rs` 用 `WindowsProvider` 跑同一套断言（2027-01-01 起 `cargo test -p uninstaller-platform` 可运行，15 passed / 0 failed）。
- 新增 `uninstaller-core` 的 `scan` 模块（T10，13 个源文件 1702 行，全部 ≤200 行）：阶段 A（缓存预热 / 快速扫描）与阶段 B（补充来源 + 大小估算 + 清理项构造）、四类分组（`Apps`/`System`/`Hidden`/`Store`，判定顺序 Store → Hidden → System → Apps）、去重回退来源标签聚合（复用 `DedupKey` 既有指纹，未改动 `search::dedup` 冻结的黄金向量算法）、大小估算预算（深度 8 / 条目 50 000 / 时间 2000ms）与「估算」标记、最近安装排序；AC-01-2 用例断言 HKLM 64 位与 `Wow6432Node` 同应用仅 1 行、来源标签 2 个、四类分组计数之和 = 去重后条目总数；AC-01-4 用例断言 Store 不可用与大小不可读只记 Warn + 降级且扫描完成率 100%。
- 落地 D7 `partial_path` 处置：扫描阶段构造 `CleanupItem` 时对 `resolved=false` 记录把 `risk` 抬到 `>= caution`（不降级更高的 `critical`/`locked`）且 `selected = false`，单测断言其不计入 `totals.selected`（`scan::tests_d7` 四个用例）。
- 新增 `apps_cache` 的 SQLite 端（B-04，`uninstaller-platform` 的 `db` 模块，`#[cfg(all(windows, feature = "sqlite"))]`）：DDL 含 `source_fingerprint TEXT NOT NULL`，写入为 `INSERT ... ON CONFLICT(id) DO UPDATE`，实现 `DbSink`（事务内写入）与错误归一（保留 `SQLITE` 扩展错误码）。
- 阶段 A 万级条目纯逻辑性能回归单测（10 000 条合成 `RawAppRecord`，5 轮采样取 P95）：实测 `STAGE_A_10K_P95_MS=1326`（预算 3000ms）。
- 新增 core 搜索视图链路（T11，9 个源文件全部 ≤200 行）：`search/query.rs`（`Query` 按字符截断至 256 并归一化，`truncated` 供「已截断」提示）、`search/sort.rs`（名称/大小/安装日期/更新日期 × 升降序，**未知值恒排末尾且不随方向翻转**，同键按归一化名称→`id` 兜底，`sort_apps` 与 `sorted_indices` 同口径）、`search/view.rs` + `search/view_rows.rs`（`ListView`：`clear_query` 即 AC-02-2 的一次性 Esc 清空、`set_group` 保留搜索词/筛选/排序、`set_column_px` 夹到 48px 下限、`persist_into` 写回 `AppConfig.sorting`/`columns`、`from_config` 重启复原、`rows()` 搜索词空按 `SortState` 排序而非空先按得分再兜底、`empty_state`/`group_total` 支撑空态与计数）；单测覆盖 AC-02-2、AC-02-3（配置序列化→`parse_config_json`→`from_config` 往返）、AC-02-4 与 TC-SEARCH-001/004/005/006。
- 万级条目搜索性能回归单测（10 000 条，含得分排序）：`cargo test -p uninstaller-core --release search_10k` 实测 `SEARCH_10K_P95_MS=13`（预算 100ms）；`dev` profile 同用例 137ms，仅作 ≤400ms 退步护栏，不作验收。
- 落地 Rust 工作区与构建骨架（T07）：根 `Cargo.toml`（`members` 三 crate + `exclude = ["crates/uninstaller-driver"]`、`resolver = "2"`、`edition = "2021"`、`rust-version = "1.99"`、`license = "Apache-2.0"`、`[workspace.lints]`、按 `docs/ARCHITECTURE.md` §15.1 锁定的 `[workspace.dependencies]`、`[profile.release]`）、`rust-toolchain.toml`（`channel = "1.99"`、`components = ["rustfmt", "clippy", "rust-src"]`、`targets = ["x86_64-pc-windows-msvc", "i686-pc-windows-msvc"]`、`profile = "minimal"`）、`.cargo/config.toml`（msvc `+crt-static`）、`deny.toml`（advisories/licenses/bans/sources，禁止 `tokio`/`async-std`/`tauri`/`webview2-com`）、`Cargo.lock`；三个 crate 的 `Cargo.toml`（`uninstaller-core`、`uninstaller-platform`、`uninstaller-app`，bin 名 `rust-uninstaller`，features `manifest-installed`（默认）/`manifest-portable`/`test-support`）；`crates/uninstaller-app/build.rs`（读根 `VERSION` 与 `CARGO_PKG_VERSION` 比对、不一致 panic；build 号优先 `BUILD_ID` 否则按 UTC 生成 `yymmddhhmm`；只注入 `APP_VERSION`/`APP_BUILD_ID` 不回写 `VERSION`；`manifest-installed` 与 `manifest-portable` 同时开启时 panic（B5）；生成 `resources/app.rc` 并调用 `embed-resource` 嵌入图标与 manifest，缺 `rc.exe`/`windres` 时优雅跳过并打印 `cargo:warning`）；`resources/app.manifest`（`requireAdministrator`）与 `resources/app.portable.manifest`（`asInvoker`）互斥、自研最小合法图标 `assets/app.ico`（16/32/48 BMP + 256 PNG）。
- 新增 core 规则基座 `crates/uninstaller-core`（T08，50 个源文件 / 5407 行，单文件 ≤200 行，`#![forbid(unsafe_code)]`，不依赖 `windows`/`rusqlite`/`crossbeam-channel`）：`types`（`InstalledApp`、`DedupKey`、`CleanupItem`、`AppConfig` 与各分节、`RiskLevel`、`TraceSession`、`PendingDeleteEntry`、`StartupEntry`、`BatchJob`、`ExportPayload` 等）；`errors`（`ErrorCode{stable, raw}` 两段式稳定码 `<域>.<状态>` + `CoreError` 分派 + `ErrorCode::*` 关联常量）；`i18n`（`Locale` 简中/繁中/英文、`html_lang`、回退链、`validate_language` 严格解析与 `config.language_invalid` 语义）；`config`（`parse_config_json`：默认值 + 深合并 patch、schema 版本检查、枚举字段非法回退与 `telemetry.enabled` 强制关闭）；`policy`（`SafePath`/`SafeRegKey` 边界校验、`ProtectedRules` 受保护系统目录与发布者、`ExclusionRules` 用户排除与注册表通配、`RiskInput`/`classify` 六规则与 `RiskVerdict`、`PolicyGateway`）；`search`（`normalize_name`、去重指纹（中文名 + 空发布者、空白折叠等价、ProductCode 有/无、零宽字符）、模糊匹配与筛选排序）；`db`（`DbSink` trait、`DbRequest`/`DbReply`/`NullDbSink`）；`provider`（`PlatformProvider`/`AppSourceProvider`/`IconProvider`/`ProcessProvider`/`CommandRunner`/`ProtectedOps`/`ServiceProvider`/`ComProvider`/`ShellProvider`/`SchedulerProvider`/`TraceProvider`/`ElevationProvider` 等全部 trait 与记录类型，及可注入时钟的 `FakePlatformProvider`）；随附 61 个单元测试（含 §15.4 哈希与规则用例）。
- 新增 `crates/uninstaller-platform` 与 `crates/uninstaller-app` 最小可编译骨架：platform 提供 `SystemClock`、`WindowsProvider`（`SystemPaths` 由环境变量构造、`capabilities()` 仅 `registry_uninstall = true`，其余能力待 T09 探测）与 `map_win32_error`（`ERROR_ACCESS_DENIED`/`ERROR_SHARING_VIOLATION`/`ERROR_FILE_NOT_FOUND`/`ERROR_ALREADY_EXISTS`/`ERROR_SERVICE_ALREADY_RUNNING`/`ERROR_CANCELLED`/`ERROR_CALL_NOT_IMPLEMENTED` 等映射）；app 提供 eframe 0.38.1 最小窗口（`App::ui`）与页脚版本文本 `V{APP_VERSION}· build {APP_BUILD_ID}`。**M1 的列表、搜索、详情、权限与 i18n 界面尚未实现（T09~T16）。**
- 新增根 `LICENSE`（Apache-2.0 全文，版权行 `Copyright 2026 Sut`；T03），与 `Cargo.toml` 的 `license = "Apache-2.0"` 一致。

### 变更

- 构建矩阵 B1/B3 解阻（2027-01-01）：本机仅有 MSVC BuildTools 14.44.35207（Hostx64 + `lib\x64`、无 Windows SDK），以 `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER` + `LINK=/LIBPATH:` + `RUSTFLAGS="-C target-feature=+crt-static"` 组合使 `x86_64-pc-windows-msvc` 可链接——**B1 构建并冒烟通过**（`reports/artifact/rust-uninstaller-0.1.0-msvc-installed.exe`，10 887 680 B，sha256 `6d02aea5…98fe1`，启动窗口 1100×720 且 353 条真实数据）、**B3 便携模式构建通过**；B2/B4（i686）因缺 MSVC `lib\x86` 报 `LNK2001: _memcpy` 受阻、`--features sqlite` 因缺 UCRT/SDK 头（`C1034: stdarg.h`）仍受阻；两产物因缺 `rc.exe` 未嵌入 manifest/图标，故 manifest 断言不成立、B1~B4 整体记「部分通过、不记为通过」。实测记录回写 `docs/QA-PLAN.md` §3.3、`docs/TASKS.md` T16、`docs/STATE.md`。
- `crates/uninstaller-app/src/ui/` 的测试按用途拆分：`tests_ui.rs`（查询型断言，搜索呈现预算用例移出后由 205 行降到 179 行，回到 ≤200 红线内）、`tests_perf.rs`（性能预算）、`tests_ids.rs`（id 审计）、`tests_theme.rs`（对比度）；`tests_ui.rs` 的 `serialize`/`harness` 改为 `pub(super)` 供兄弟测试模块复用。
- `docs/QA-PLAN.md` §6.18：补 M1 本机性能参考值（release 冷启动 3 轮 3111/1420/1800ms、阶段 A `STAGE_A_10K_P95_MS=1881`、搜索呈现 `SEARCH_10K_PRESENT_MS=7.0`），并标注「非基准机 ENV-06，不作验收通过」。
- `docs/UI-UX-SPEC.md` §7.1：`border.strong` 色值按 TC-THEME-005 复核结果改为明 `#7F858F`、暗 `#7A8290`，并补复核结论与待裁决项；`docs/QA-PLAN.md` §6.11 记录逐 token 实测值与处置。
- T16 门禁自检（2027-01-01，仅落可执行项）：GATE-01/02/03 全绿（app 42 / core 90 / platform 18）；GATE-06 licenses/bans/sources 离线全绿、advisories 因网络与本地缓存缺 `atk v0.19.0` 未跑；GATE-07 以本地 advisory-db 运行退出 0（无漏洞、4 条 `unmaintained` 为既有允许项）；GATE-08 归档 `reports/sbom/*.cdx.json` 与 `reports/artifact/`（exe + `Cargo.lock` + sha256）；B5 反向用例按预期失败、B6 版本一致；GATE-04/05 覆盖率、B1~B4 构建矩阵与 Win7 冒烟仍不可执行，不记为通过。
- 文档回写：`docs/ARCHITECTURE.md` §3 模块表补 `platform::gl`、`app::i18n`、`app::ui::gl_error` 与 `state/{actions,config_io}`，§15.6 增规则 7（M1 只落 zh-CN 词条表）；`docs/API-REFERENCE.md` §8/§6.3 同步；根 `Cargo.toml` 移除重复的 `Win32_UI_Shell` feature 行。
- `docs/ARCHITECTURE.md`：§15.1 平台能力矩阵的 OpenGL 行回写 **E-02 落点结论**（`platform::gl` + `app::UiApp::check_gl` + `app::ui::gl_error`，含 debug 复核入口与日志路径）；`docs/TASKS.md` 的 T15 状态改为「代码完成，ENV-01~04 受 D11 阻塞（不记为通过）」；`docs/STATE.md` 重写为 T15 轮（2027-01-01）。
- 界面文案来源统一（T14）：`ui/{shell,toolbar,filter_bar,banner,status_bar,detail_panel,format}.rs`、`ui/list/{app_list,row_menu,columns}.rs`、`state/{actions,config_io,scan_bridge}.rs` 的全部用户可见文案改由 `i18n::t()`/`tf()` 取词条；`state/actions.rs` 的 `Plan::Missing` 由成品文案改为携带词条键，`execute` 时才取文案（判定层保持纯函数）；分组与筛选词条统一落在 `label.group.*`/`label.filter.*` 域下。
- `state/config_io.rs` 的 `load_config` 改为遍历 core `ParsedConfig.issues` 并按 `ConfigIssue.level` 记日志（`config.language_invalid` 记 Warn 并在状态栏提示「语言值非法，已回退 zh-CN」），字段级回退不再静默。
- `docs/TASKS.md`：T09/T13/T14 按归档规则移入 §3 已完成区（附判据实测记录），T11 备注「配置落盘已由 T13 闭合，仅剩真机重启复跑」；`docs/STATE.md` 重写为 T14 轮（2027-01-01）。产品版本 `0.1.0` 与 build `2612301639` 不变（M1 未发版）。
- 根 `Cargo.toml` 的 `windows` feature 增列 `Win32_UI_Shell`（T13 的 `ShellExecuteW` 跳转与提权）；架构文档 §15.1 的 feature 清单回写待架构师轮。
- `crates/uninstaller-app/src/ui/shell.rs` 的主轴分区改用**显式 `Rect` + `ui.scope_builder`**：eframe 0.38 的 `App::ui` 只给根 `Ui`，在根 `Ui` 内嵌套 `egui::Panel::left/right/bottom` 不会收缩父可用矩形（两个 `bottom` panel 会重叠、后绘制的行被裁掉），`ui.allocate_ui_with_layout` 的流式推进也会按子 `Ui` 实际占用逐帧下移把页脚挤出窗口；现固定取 `ui.clip_rect().bottom()` 作窗口底边、宽度取 `max_rect().width()`。实现口径记入 `docs/STATE.md` 已知坑 1、2。
- `docs/TASKS.md`：T09 状态改为已完成（`cargo test -p uninstaller-platform` 15 passed，L2 契约测试解阻），T13 改为进行中并写明已完成项与未闭合项；`docs/STATE.md` 重写为 T13 轮（2027-01-01）。产品版本 `0.1.0` 与 build `2612301639` 不变（M1 未发版）。
- `docs/TASKS.md`：T12 归档进 §3 已完成区（判定为已完成，附判据实测记录），T11 状态改为「core 侧与 UI 接线已闭合、仅配置落盘待 T13」；`docs/STATE.md` 重写为工程师轮（2027-01-01）；`README.md` 当前状态段同步为「T12 已实现列表界面骨架，剩余 T13~T16」。产品版本 `0.1.0` 与 build `2612301639` 不变（M1 未发版）。
- `crates/uninstaller-core/src/search/fuzzy.rs` 引入预编译 `Matcher`（查询归一化与分词在循环外只做一次，单条条目在原字符串上逐字符扫描、不拼接不分配中间串；整串奖励只看归一化名称），`fuzzy_match` / `fuzzy_match_fields` 保持原签名；`crates/uninstaller-core/src/search/filter.rs` 抽出 `passes` / `filter_apps`，`search` 复用 `Matcher` 与同一筛选判定（随本轮提交入库）。
- `docs/TASKS.md`：T11 状态改「进行中（core 侧已落码实测、UI 随 T12）」并写明已完成项、实测数字与未闭合项；`docs/STATE.md` 重写为工程师轮（2027-01-01）。产品版本 `0.1.0` 与 build `2612301639` 不变（M1 未发版）。
- `crates/uninstaller-platform/Cargo.toml`：`rusqlite` 改为可选依赖并新增 feature `sqlite = ["dep:rusqlite"]`（默认关闭；本机缺 `cl.exe` 与 Windows SDK 头文件，`libsqlite3-sys` 的 bundled 构建不可用，关闭以免阻断 T09 的 `--target x86_64-pc-windows-msvc` 类型检查）；新增 `tracing` 依赖（降级日志）；新增 `[dev-dependencies] uninstaller-core`（`features = ["test-support"]`）供契约测试复用共享断言。
- `crates/uninstaller-app/Cargo.toml` 以 `muda = { workspace = true }` 精确引用根 `Cargo.toml` 已锁定的 `muda = "0.22.3"`（pin 验收点，防版本漂移）；根 `Cargo.toml` 的 `windows` feature 增列 `Win32_System_LibraryLoader`、`Win32_UI_HiDpi`（`GetProcAddress` 与 DPI 探测）。
- `docs/TASKS.md`：T09/T10 状态改「受阻」并写明卡点与已完成项（L2 契约测试 platform 端与 `apps_cache` SQLite 端受环境阻断；`cargo check -p uninstaller-platform --target x86_64-pc-windows-msvc` 退出 0）；`docs/STATE.md` 重写为工程师轮（2026-12-31）。产品版本 `0.1.0` 与 build `2612301639` 不变（M1 未发版）。
- 门禁工具（T02）：`cargo install --locked cargo-llvm-cov cargo-deny cargo-audit` 在本机失败（`error calling dlltool 'dlltool.exe': program not found` → `could not compile windows-sys (lib)`），改用 GitHub Release 预编译二进制安装 `cargo-llvm-cov 0.9.4`、`cargo-deny 0.22.3`、`cargo-audit 0.23.0`、`cargo-cyclonedx 0.5.10`；`cargo deny --offline check` 退出 0、`cargo audit --no-fetch` 退出 0（4 条 `unmaintained` 告警，无漏洞告警）；`cargo llvm-cov` 因目标 std 缺 `profiler_builtins` 无法实测覆盖率，已按 `docs/QA-PLAN.md` §3.2 降级顺序 ③ 书面回写 `docs/QA-PLAN.md` §3.2、`docs/ARCHITECTURE.md` §15.3 与 `docs/STATE.md`。
- `deny.toml` 许可证白名单补 `OFL-1.1` 与 `Ubuntu-font-1.0`（`epaint_default_fonts` 内嵌字体所需）；三处 path 依赖（app→core、app→platform、platform→core）补 `version = "0.1.0"` 以消除 `wildcards = "deny"` 拒绝。
- `.gitignore` 追加 `/resources/app.rc`（`build.rs` 生成，不入库）。
- `docs/TASKS.md`：T01/T02/T03 移入 §3 已完成区（完成日期 2026-12-31），§4 标注无待执行项，T07/T08 状态改「受阻」并写明卡点，§7 D2/D3/D4 补落地记录；`docs/STATE.md` 重写为工程师轮（2026-12-31）；`docs/QA-PLAN.md` §3.2 与 `docs/ARCHITECTURE.md` §15.3 追加工程师实测记录（不改变行号）。产品版本 `0.1.0` 与 build `2612301639` 不变（M1 未发版）。

### 修正

- 修正 manifest 从未嵌入二进制（B1/B3 判据缺口的真实根因）：`build.rs` 生成的 `resources/app.rc` 只有图标 + VERSIONINFO，缺 `RT_MANIFEST`（`1 24`）资源。现 `render_rc` 写入 `1 24 "<manifest>"`，并把渲染与资源编译拆到新文件 `crates/uninstaller-app/build_support.rs`（`include!` 展开，两侧均 ≤200 行）；`embed-resource` 不可用时回退到自建 `windres` 调用（`RC_WINDRES` 指程序、`RC_PREPROCESSOR` 指预处理器如 `cl.exe /EP`）并以 `cargo:rustc-link-arg` 交给链接器，均不可用才告警跳过。实测：B1 产物含 `level="requireAdministrator"`（sha256 `d9b9dc99…b4610`）、B3 便携产物含 `level="asInvoker"`（sha256 `8251622f…5965a`），`.rsrc` 段 0x5068 与 `windres` 产物一致；fmt/clippy/test（app 50 / core 90 / platform 18）全绿。
- 修复 `crates/uninstaller-platform/src/windows_impl.rs` 的 `%SystemDrive%` 路径缺陷：环境变量给的是 `C:` 形态，`PathBuf::is_absolute()` 为假，导致 `docs/QA-PLAN.md:92` 的 L2 共享断言与 platform 单测失败；新增 `drive_root()` 统一补根分隔符（`C:\`）。
- 修复 `crates/uninstaller-platform/src/capabilities/probe.rs::restart_manager_session_available` 的**堆缓冲区越界写**：`RmStartSession` 会写入 `CCH_RM_SESSION_KEY`(32) 字符会话键 + NUL，原实现传入约 18 字符的 `to_wide("ru-cap-rm-<pid>")` 堆缓冲，覆写堆元数据，导致 `cargo run` 与 kittest **随机** `STATUS_HEAP_CORRUPTION` / `STATUS_STACK_BUFFER_OVERRUN` 崩溃；改为固定 `[0u16; 32 + 1]` 缓冲后，能力探测 0/20 失败、GUI 连续启动 6/6 存活。
- 修复 `crates/uninstaller-platform/src/registry/installer_products.rs::read_property` 的长度探测口径：改为先以 `lpValueBuf = None` 探测所需长度再精确分配，且探测返回 `ERROR_SUCCESS`（非 `ERROR_MORE_DATA`）也视为成功，否则 MSI 产品被全部丢弃（曾致 `records=0`；修复后 `records=267`）。

### 文档

- 补 `docs/ARCHITECTURE.md` §4.2.1「M1 落地与蓝图的差异」表：登记 `platform/gl.rs`、`app/ui/theme.rs`（蓝图原列 `src/theme/mod.rs`）、`ui/gl_error.rs`、`app/ui/{tests_ui,tests_perf,tests_ids,tests_theme}.rs`、`ui/list/row_menu.rs`、`state/{actions,config_io}.rs` 与 `app/i18n/` 的实际落点，架构回写项闭合。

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
- 文档一致性与裁定回写（M1 首批落码后，架构师轮）：按 `git ls-files --cached --others --exclude-standard` 实测统一计数为 `docs/` 16 份、全仓库 Markdown 20 份、工作树 **89 个文件**（文档侧 23 + 工程侧 66）；`README.md`「仓库结构」由 22 文件扁平列表重画为逐文件 89 文件树（自检与清单一一对应，0 缺失 0 虚构）；`docs/PROJECT-KICKOFF.md` §4.1 重列交付物基线、§8.2 B 换为已落码工程目录树、§3.1/§6.2/§8.1/§8.4 同步；`.github/CONTRIBUTING.md` §10 计数事实与 §12 许可状态、`docs/IMPLEMENTATION-SPEC.md` §0/§6/§8/§9.1/§10.2、`docs/QA-PLAN.md` §3.2 GATE-08 行、`docs/TASKS.md` §3/§8、`docs/STATE.md` 同步；三项裁定回写：① `norm()` **本轮不做完整 NFKC**、不新增 `unicode-normalization`（边界见 `docs/ARCHITECTURE.md` §15.4 与 `docs/IMPLEMENTATION-SPEC.md` §8.2）；② SBOM 归档 **`/reports/sbom/<crate>.cdx.json`**（`/reports/` 已在 `.gitignore`，属长期产物）；③ **本轮保持 `0.1.0` / `V0.1.0· build 2612301639` 不升版**，待 T16「M1 出口门禁」通过时统一升 `0.2.0` 并同步 `VERSION`、README 徽章与页脚、本文件版本小节、全部文档信息表与 `Cargo.toml` 的 `[workspace.package].version`；依赖落地偏差（`egui_kittest` feature `["eframe"]`、`edition = "2021"` + `resolver = "2"`、精确小版本由 `Cargo.lock` 锁定、`deny.toml` 白名单 `OFL-1.1`/`Ubuntu-font-1.0`）记入 `docs/ARCHITECTURE.md` §15.1 与 `docs/IMPLEMENTATION-SPEC.md` §6.2；修正因 `docs/TASKS.md` 行数变化失准的 `docs/TASKS.md:<行号>` 引用；`.github/CONTRIBUTING.md` §4 现状行与 `docs/QA-PLAN.md` §0 交付边界由「仓库尚无 `Cargo.toml`/无源码」更新为 M1 首批落码现状；`docs/ARCHITECTURE.md`/`docs/DATA-MODEL.md`/`docs/QA-PLAN.md`/`docs/UI-UX-SPEC.md` 文档信息表的「文档状态」由「M0 阶段，仅文档」更新为「M0 文档基线已交付；M1 首批落码进行中」，`docs/API-REFERENCE.md`、`docs/EXAMPLES.md`、`docs/FAQ.md` 的「当前无源码」表述同步为「已有 M1 首批源码、无可执行产物」。产品版本 `0.1.0` 与 build `2612301639` 不变。
- 文档缺陷修复（QA 独立验收后，架构师轮，只改文档、不碰代码、未提交 git）：按 QA 结论清除文档口径残留——① 陈旧 M0 表述：`.github/CONTRIBUTING.md` §1 文档状态与「当前阶段」行、`docs/EXAMPLES.md` §0 与 §6 现状行、`docs/PROJECT-KICKOFF.md` §0 开工判定 / §3.2 阻塞原因（AC-01-1、AC-01-2、AC-13-1、AC-05-2、AC-05-4）/ §3.4 AC-05-2 行 / §4.3 构建产物与 `LICENSE` 行 / §7.2 B-03 / §7.3 R-03、R-05 / §8.3 A「明确不属于 M1」、`docs/CLI-REFERENCE.md` §1 交付状态行与 `docs/USER-GUIDE.md` 开头说明全部改为 M1 落码后的现状（工程骨架已落码、T07/T08 代码完成而判据受环境阻塞、去重键已有 core 实现、`LICENSE` 已按 D4 以 Apache-2.0 落盘）；② 已废除的 `/internal:apply-op` 误导性残留：`docs/EXAMPLES.md` §3 内部参数条只举现行 `/internal:pending-cleanup`（`docs/CLI-REFERENCE.md` §3.2）并注明该参数已按 D6 废除，§7 安全反例 7.4 的「正确做法」改为「便携模式保持 `asInvoker` 且不提供单动作提权写入，需管理员权限的动作直接拒绝并说明原因（D6），安装版由 `requireAdministrator` 覆盖」；③ `norm()` 口径统一：`docs/DATA-MODEL.md` §2 的 `norm(s)` 与 `docs/ARCHITECTURE.md` §15.4 逐字一致（去零宽 → 全角转半角 → 去控制字符 → 折叠空白 → trim → 小写），并注明完整 NFKC 本轮不做（裁定见 `docs/ARCHITECTURE.md:1543`）、基准用例按该口径执行；④ D7 `partial_path` 落位裁定：`risk >= caution` 与默认 `selected:false` 由 T09/T10 在扫描/记录解析阶段构造 `CleanupItem` 时写入、不在 T08 的 core 规则基座补字段，回写 `docs/IMPLEMENTATION-SPEC.md` §9.1/§10.2、`docs/ARCHITECTURE.md` §8.1、`docs/TASKS.md` T09/T10 与 §7 D7，对应 TC 已由 QA 在 `docs/QA-PLAN.md` §6.5 登记为 `TC-LEFTOVER-013`；⑤ 表格与引用：`docs/PROJECT-KICKOFF.md` §7.2 六列表补齐 B-01~B-08、B-10 九行的第 6 列，`docs/QA-PLAN.md` ENV-15 补「用途」列，B5 反向用例的 panic 位置写为仓库相对完整路径 `crates/uninstaller-app/build.rs:51`（B6 为同文件 `:36`）；⑥ 环境叙述校准：`docs/STATE.md` §3、`docs/ARCHITECTURE.md` §15.3、`docs/IMPLEMENTATION-SPEC.md` §6.5 按实测改写为「两套 MSVC 工具集（VS 2022 BuildTools `14.44.35207`、VS 18 Community `14.52.37025`）、无 Windows SDK 10（`kernel32.lib`/`rc.exe` 缺失）、PATH 无 `dlltool.exe`」，并记明默认环境下 `cargo check --workspace` 退出 0、失败发生在 `cargo test --workspace` 与 `cargo build -p uninstaller-app`（退出 101）；GATE-04 覆盖率记为「受阻未验证（`E0463` `profiler_builtins`），延后到具备可插桩工具链的环境执行，不得记为通过」。产品版本 `0.1.0` 与 build `2612301639` 不变。QA 复核后补黄金向量单测（4 组，Node sha256 独立互证）并补齐用户排除断言（Critical+locked），单测 60 → 61（`crates/uninstaller-core` 50 个源文件不变，共 5407 行）。
- 文档与计数同步（T09/T10 落码与 QA 独立验收后，架构师轮，只改文档、不碰 `crates/**`、不提交 git）：按 QA `docs/QA-PLAN.md` §6.5 已登记的 `TC-LEFTOVER-013`（D7 `partial_path`）将用例总量 183 → 184 同步至 `README.md`、`docs/PROJECT-KICKOFF.md`、`docs/QA-PLAN.md` 全部声明处，并将 `TC-LEFTOVER-001~012` 扩为 `~013`；按 difflib 逐行比对把指向 `docs/QA-PLAN.md` 且目标行 >463 的外部 `文件:行号` 引用 +1 重映射并逐条校验语义支撑；将「待 QA 登记」改为已登记 `TC-LEFTOVER-013`，`docs/STATE.md` 由工程师独占未动。
- 实施基线与依赖回写（架构师轮）：T09 的 `windows` feature 增列 `Win32_System_LibraryLoader`、`Win32_UI_HiDpi`，platform 新增 `tracing`、`[dev-dependencies] uninstaller-core(test-support)`、`rusqlite` optional + feature `sqlite`、app `muda = { workspace = true }` pin，回写 `docs/ARCHITECTURE.md` §15.1/§15.2/§6 与 `docs/IMPLEMENTATION-SPEC.md` §6.2；ADR-010 十二项运行时探测清单与 `muda 0.22.3` pin 结论同步，探测结果**代码就位、运行实测待补（带 SDK 环境执行）**，不记为通过。
- T09/T10 环境卡点措辞精确化：`docs/TASKS.md` T10 卡点补准为「`cl.exe` 不在 PATH，且缺 UCRT/Windows SDK 头文件，`cl -c` 报 `C1034: stdio.h: 不包括路径集`；GNU 侧 `dlltool` 无配套 `as.exe`，无法生成 import library」，T09 卡点同步补充 GNU 侧根因；状态仍为「受阻」，不改变判据。
- 仓库计数与 README 结构树同步：按 `git ls-files --cached --others --exclude-standard` 实测统一计数为工作树 **122 个文件**（文档侧 23 + 工程侧 99；`docs/` 16 份、全仓库 Markdown 20 份），重画 `README.md`「仓库结构」逐文件树（0 缺失 0 虚构）并同步 `.github/CONTRIBUTING.md` §10、`docs/PROJECT-KICKOFF.md` §4.1/§6.2/§8.1/§8.2、`docs/IMPLEMENTATION-SPEC.md` §0、`docs/TASKS.md` 与 `CHANGELOG.md` `[Unreleased]`。
- `CHANGELOG.md` `[Unreleased]` 同类小节合并：将两组重复的「### 新增」「### 变更」按 Keep a Changelog 单小节惯例归并为「新增 / 变更 / 文档 / 待实现」各一节，不丢条目、不改 `## [0.1.0] - 2026-12-30` 小节。
- 版本与一致性自检：保持版本 `0.1.0` / `V0.1.0· build 2612301639` / `## [0.1.0] - 2026-12-30` 三处一致，复核内部链接与目录锚点、H1 唯一、标题层级、表格列数、JSON/JSONL 示例块可解析及全部 `文件:行号` 引用不越界且语义支撑。

### 待实现

- M1 的 T13~T16（详情面板四项跳转与 UAC 权限框架、简中文案 i18n、Win7/GL 实测、M1 出口门禁）尚未实现；T11 的 `AppConfig` 落盘/重启读回随 T13 收口；当前源码覆盖 T07 工作区骨架、T08 core 规则基座、T09/T10 数据源与扫描、T11 搜索视图链路、T12 egui 列表界面。
- 受环境阻塞的 M1 判据尚无实测结果：B1~B4 四条 release 构建（本机缺 Windows SDK：`kernel32.lib`/`rc.exe`）、`cargo test --workspace`（GNU host 缺 `dlltool` 所需 binutils）、GATE-04 覆盖率（`cargo llvm-cov` 缺 `profiler_builtins`）；详见 `docs/STATE.md` 已知坑。测试与质量保证方案见 `docs/QA-PLAN.md`。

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
