# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M1 工程落地**（`v0.2.0`，未发布）；阶段：工程师落码轮（T12）——egui 应用骨架与列表 UI 落码、首屏实测可交互，并顺带闭合 T11 的 UI 段；T01/T02/T03/T12 已完成，T07/T08/T09/T10 代码完成、环境判据受阻未闭，T11 待配置落盘（T13）收口，T13~T16 未开始 |
| 本轮日期 | 2027-01-01 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | 已完成（文档基线已交付；本轮未升产品版本，`VERSION` 仍为 `0.1.0`） |
| M1 列表扫描 | v0.2.0 | **进行中**：T01/T02/T03 已完成；T07/T08 代码完成、环境判据受阻；T09/T10 落码、platform 运行判据与 `apps_cache` SQLite 端受阻；T11 core 侧与 UI 接线已闭合、仅配置落盘待 T13；**T12 已完成（本轮）**；T13~T16 未开始 |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度任务 T18~T22；`installer/installer.iss` 按 D12 随 M5 的 T21 落地） |

> 已完成轮次归档（细节见 `CHANGELOG.md` `[Unreleased]` 与提交 `8918f0b`）：2027-01-01 工程师 T11 落码轮——core 搜索视图链路（`query`/`sort`/`view`/`view_rows`）+ 预编译 `Matcher`，`cargo test -p uninstaller-core` 90 passed、`SEARCH_10K_P95_MS=13`（release）。

---

## 2. 本轮做了什么（2027-01-01：工程师落码 T12 egui 应用骨架与列表 UI）

1. **应用骨架 `crates/uninstaller-app/src/app.rs`、`src/main.rs`、`src/version.rs`**：`UiApp::new` 注入 CJK 字体与符号回退（`ui/fonts.rs`：`C:\Windows\Fonts\Deng.ttf` 优先，回退 `simhei`/`simfang`/`msyh`，另加载 `seguisym.ttf`）、构造 `AppState` 与 `WindowsProvider` 能力探测，首帧执行一次 `refresh()`；窗口 1100×720（最小 880×560），标题 `rust-uninstaller {APP_VERSION}`。
2. **语义 id 清单 `ui/ids.rs`**：`docs/UI-UX-SPEC.md` §10 的 **33 个 id 全量常量** + `ALL`（供覆盖率断言）+ `M1_IMPLEMENTED`（本轮真实渲染的 13 个）+ 4 个单测（全量唯一、M1 子集自洽、`app-version` 与 `app-version-footer` 不重复、kebab-case 格式）。语义固化：`app-version` 是**详情面板里选中应用**的版本，产品版本只在 `app-version-footer`。
3. **布局 `ui/shell.rs`**：按 `docs/UI-UX-SPEC.md` §2 顺序——菜单栏（文件/操作/视图/工具/帮助）→ `permission-banner`（仅 `read_only`）→ `toolbar-container`（搜索框 + 分组 ComboBox + 排序 ComboBox + 卸载/强制删除/刷新）→ 左列（`filter-bar` → `sort-header` → `app-list` → 页脚行 `group-switcher` + 统计 + `app-version-footer`）+ 右 `app-detail-panel`。分区**一律显式 `Rect` + `scope_builder`**（eframe 0.38 的 `App::ui` 只给根 `Ui`，在根 `Ui` 里嵌套 `Panel::left/right/bottom` 不会收缩父可用矩形，逐个 `Panel` 会互相覆盖——见已知坑 1）。快捷键：F5 刷新、Esc 先关「关于」再清空搜索、Ctrl+F 聚焦搜索、Ctrl+A 全选可见行。
4. **列表与虚拟滚动 `ui/list/{mod,columns,app_list}.rs`、`ui/widgets/virtual_list.rs`**：`show_rows` 虚拟滚动（行高 40，仅绘制可视区间）；四列 `Program Name`/`Size`/`Installed On`/`Traced`，表头点击排序（同列翻转、跨列取升序）、列分界线拖动经 `set_column_px` 夹到 `MIN_COLUMN_PX=48`；行内 `WidgetInfo::selected(Role::ListItem)`、tooltip 显示名称/发布者/安装位置。
5. **工具栏与筛选栏 `ui/toolbar.rs`、`ui/filter_bar.rs`**：搜索框（hint「搜索名称 / 发布者 / 路径」、清空按钮、Ctrl+F 聚焦）、分组与排序 ComboBox（补 `widget_info` 可访问名）、卸载/强制删除/刷新（未选或 M1 未实现时禁用）；`filter-bar` 三态（全部/Traced/最近安装）+ 已选计数 + 批量按钮（禁用）+「搜索呈现 X ms」与扫描状态（`.truncate()` 防溢出到详情面板）。
6. **详情面板 `ui/detail_panel.rs`**：去掉 `Panel::right`（外框由 `shell` 划 `Rect`），0 选 →「未选择条目」；1 选 → 名称/版本（`app-version`）/发布者/大小（含「估算」标记）/安装日期/安装位置/来源键（`app-source-key` + 复制）；多选 → 计数与合计大小。
7. **页脚 `ui/group_switcher.rs` + `ui/status_bar.rs`**：四分组 `selectable_label` 带计数；状态栏右段「共 N 项 · 合计 X（· 估算 N 项）」+ `app-version-footer`（`footer_text()`）。
8. **修复两个真实运行时缺陷（platform 侧）**：
   - `capabilities/probe.rs::restart_manager_session_available` **堆缓冲区溢出**：`RmStartSession` 会写入 `CCH_RM_SESSION_KEY`(32) 字符会话键 + NUL，原实现传入约 18 字符的 `to_wide("ru-cap-rm-<pid>")` 堆缓冲 → 覆写堆元数据，导致 `cargo run` 与 kittest **随机** `STATUS_HEAP_CORRUPTION` / `STATUS_STACK_BUFFER_OVERRUN` 崩溃。改为 `let mut key = [0u16; 32 + 1];` 后能力探测 0/20 失败、GUI 连续 6/6 存活。
   - `registry/installer_products.rs::read_property` **长度探测口径错误**：改为先以 `lpValueBuf = None` 探测长度再精确分配；探测返回 `ERROR_SUCCESS`（不是 `ERROR_MORE_DATA`），故判定条件必须是 `probe != ERROR_SUCCESS && probe != ERROR_MORE_DATA` 才返回 `None`，否则 MSI 产品全被丢弃（曾致 `records=0`，修复后 `records=267`）。
9. **判据实测**（A 组在 `RUSTUP_TOOLCHAIN=1.99-x86_64-pc-windows-gnu RUSTFLAGS="-C linker=rust-lld"` + `.tmp/dlltool` 入 PATH 下执行）：

```text
A1 cargo run -p uninstaller-app（debug）               → 首屏可交互，1100×720 客户端逐项核对：标题/五个菜单/搜索框 hint/两个 ComboBox/三个按钮/filter-bar 三态+批量按钮+搜索呈现 ms/四列表头/真实 353 行（含中文名「2007 Office system 兼容包」、5.6 MB、2026-12-30）/右侧「未选择条目」/页脚 Apps(353)·System(20)·Hidden(10)·Microsoft Store Apps(87) + 共 353 项 · 合计 28.3 GB + V0.1.0 · build 270101132
A2 连续启动 6 次                                        → 6/6 ALIVE，无 STATUS_HEAP_CORRUPTION
A3 cargo test -p uninstaller-app -- --test-threads=1     → test result: ok. 22 passed; 0 failed
A4 cargo test -p uninstaller-app --release search_presentation → SEARCH_10K_PRESENT_MS=7.0（budget=100）
A5 cargo test -p uninstaller-core                        → test result: ok. 90 passed; 0 failed
A6 cargo fmt --all -- --check                            → 退出 0
A7 cargo clippy --workspace --all-targets -- -D warnings  → 退出 0（仅 build.rs 的 cargo:warning：资源编译已跳过（missing compiler: windres））
```

10. **未闭合项**：`cargo test -p uninstaller-app` **必须加 `--test-threads=1`**（并行时多次启动 eframe/kittest 与真实注册表扫描争资源，仍偶发底层崩溃，RM 修复后尚未系统复测非单线程口径）；T11 的 `AppConfig.sorting`/`columns` 落盘与重启读回随 T13（core 无配置文件服务）。
11. **未改动**：`VERSION`（仍 `0.1.0`）、`README.md` 版本徽章与页脚（`V0.1.0· build 2612301639`）、`CHANGELOG.md` 的 `[0.1.0]` 版本小节、`PROMPT.md`。M1 期间不升版，待 T16 门禁通过统一升 `0.2.0`。

---

## 3. 已知坑

1. **eframe 0.38 只有 `App::ui(ui, frame)`，嵌套 `Panel` 不会收缩父 `Ui`（新，本轮最大坑）**：`egui::Panel::left/right/top/bottom(id).show(ui, …)` 在根 `Ui` 内套用时，父 `Ui` 的 `available_rect` 不被可靠收缩，两个 `bottom` panel 会重叠、后绘制的行被裁掉或画到窗口外。**结论：主轴分区一律用显式 `Rect` + `ui.scope_builder(UiBuilder::new().max_rect(r).layout(..))`，并取 `ui.clip_rect().bottom()` 作为窗口底边**（`ui.max_rect().bottom()` 在本工程的根 `Ui` 里可能比真实客户区大，本轮曾观测到 750 vs 720，曾导致页脚被顶出可视区）。
2. **`ui.allocate_ui_with_layout` 的流式推进不可依赖（新）**：在 `top_down` 里给子 `Ui` 固定高度后，父游标仍按子 `Ui` **实际占用**推进（`ScrollArea` 的 `auto_shrink(false,false)` 会撑满），逐帧下移，导致页脚从 672 漂到 705 并出屏；同时上一次全宽子 `Ui` 会把游标推到右边界，使 `ui.available_width()` 变成 0（页脚宽度为 0、内容完全不可见，且不报错）。**结论：页脚与列表都用绝对 `Rect`，宽度取 `max_rect().width()` 而非 `available_width()`。**
3. **GUI 截图必须抓客户区，不要用 `PrintWindow`（新）**：`PrintWindow(hwnd, hdc, 2)` 在本机把标题栏也画进去（约 31px），画面整体下移 31px，会让人误判「底部页脚缺失/出屏」。可行做法：`GetClientRect` + `ClientToScreen` + `Graphics.CopyFromScreen`；debug 版窗口创建较慢，需 `-Wait 10~15` 秒再抓。排查布局时先用像素扫描（`Bitmap.GetPixel`）确认行位置，不要只靠目测。
4. **GNU 宿主需要 `dlltool.exe` 与配套 `as.exe`（延续，更新）**：`dlltool` 生成 import library 时会 `CreateProcess` 调用 `as`，缺它报 `dlltool.exe: CreateProcess`。本机解法：解包 MSYS2 `mingw-w64-x86_64-binutils` 到 `.tmp/binutils/`，把 `dlltool.exe`、`as.exe` 与 4 个依赖 DLL（`libintl-8`/`libz-1`/`libzstd`/`libiconv-2`）拷进 `.tmp/dlltool/`，**只把这一个目录加入 PATH**（整个 binutils 目录会引入 `windres`，让 `build.rs` 去编译 `resources/app.rc` 而失败）。
5. **`RmStartSession` 会话键长度固定 32（新，已修）**：缓冲区至少 `CCH_RM_SESSION_KEY + 1` 个 `u16`，小于此长度会静默写越界破坏堆，表现为随机的进程崩溃而非错误码。同类 Win32「输出缓冲区」调用需先查契约再分配。
6. **L2 契约测试的 platform 端不可运行（延续，阻塞 T09 判据）**：`cargo test -p uninstaller-platform` 仍受 `dlltool`/MSVC 限制；仅以 `cargo check -p uninstaller-platform --tests --target x86_64-pc-windows-msvc` 退出 0 作为「测试代码已类型检查」的证据。
7. **`apps_cache` SQLite 端不可编译验证（延续，阻塞 T10 的 B-04 运行判据）**：`--features sqlite` 下 `libsqlite3-sys` 的 bundled 构建需 `cl.exe`，该 feature 默认关闭。
8. **MSVC 链接不可用（延续）**：两套 MSVC 工具集均无 Windows SDK 10，`x86_64-pc-windows-msvc` 不可链接；可行路径沿用 GNU + `RUSTFLAGS="-C linker=rust-lld"`。
9. **覆盖率不可实测（GATE-04 降级 ③，延续）**：`cargo llvm-cov` 报 `error[E0463]: can't find crate for profiler_builtins`。**覆盖率判据受阻未验证，不得记为通过**；本轮新增的 app `ui/**` 同样未纳入统计。
10. **kittest 与真机口径（更新）**：`cargo test -p uninstaller-app` 的既定口径是 `-- --test-threads=1`（22 passed）；并行口径在 RM 修复后尚未系统复测。kittest 按 `docs/QA-PLAN.md` §3.6 仍为**非阻断**。
11. **文件行数红线**：`crates/uninstaller-core/src/provider.rs` 恰为 200 行、`search/tests.rs` 186 行、`search/view.rs` 152 行；本轮 `ui/shell.rs` 也接近 200 行（分区函数已拆），后续加内容须先拆分。
12. **外部环境未验证（D11 延续）**：ENV-01~ENV-16 快照 VM、性能基准机、Win7 SP1 实机与 RDP 会话仍不可用；`installer/installer.iss` 按 D12 不随 M1（归 T21）。

---

## 4. 下一步

- **需主理人推进**：① 安装 Windows SDK（或提供带 SDK 的 runner）解阻 `cargo test -p uninstaller-platform`、`--features sqlite` 与 `cargo llvm-cov`；② 确认 T12 归档口径（本轮已按判据实测归档进 `docs/TASKS.md` §3）。
- **需 QA**：T12 独立验收（`cargo test -p uninstaller-app -- --test-threads=1`、`ui/tests_ui.rs` 7 个 kittest 用例、`ui/ids.rs` 33 id 与 §10 一致性），并确认 `TC-SEARCH-001~006` 的 UI 段归属 T12 已闭合。
- **需架构师**：`crates/uninstaller-app/src/ui/**`（`ids`/`format`/`fonts`/`shell`/`toolbar`/`filter_bar`/`list`/`detail_panel`/`group_switcher`/`status_bar`/`banner`/`widgets`）与 `state/**`（`app_state`/`view_cache`/`scan_bridge`）的模块表需回写 `docs/ARCHITECTURE.md` §3/§9.1 与 `docs/API-REFERENCE.md`；布局实现口径（显式 `Rect` + `scope_builder`）建议记入 `docs/UI-UX-SPEC.md` §2 的实现注记。
- **下一轮工程师任务**：`docs/TASKS.md` §5 第一条「未开始且未被阻塞」的任务 = **T13 详情面板、四项跳转与 UAC 权限框架**（含 `AppConfig` 落盘/读回，顺带收口 T11 的最后一格 AC-02-3）。
- **版本**：本轮保持 `0.1.0` / `V0.1.0· build 2612301639` **不升版**；待 T16「M1 出口门禁」通过时统一升 `0.2.0`，并同步 `VERSION`、`README.md` 徽章与页脚、`CHANGELOG.md` 版本小节、全部文档信息表与 `Cargo.toml` 的 `[workspace.package].version`。

---

## 5. 本轮改动文件

| 文件 | 动作 / 行数 |
| --- | --- |
| `crates/uninstaller-app/src/ui/ids.rs` | 新增：33 个语义 id 常量 + `ALL` + `M1_IMPLEMENTED` + 4 个单测 |
| `crates/uninstaller-app/src/ui/shell.rs` | 新增：主视图分区（显式 `Rect` + `scope_builder`）、菜单栏、快捷键、关于对话框 |
| `crates/uninstaller-app/src/ui/toolbar.rs` | 新增：搜索框、分组/排序 ComboBox、卸载/强制删除/刷新 |
| `crates/uninstaller-app/src/ui/filter_bar.rs` | 新增：`app-list-toolbar` 外层 + `filter-bar` 三态 + 已选计数 + 搜索呈现耗时 |
| `crates/uninstaller-app/src/ui/list/mod.rs`、`columns.rs`、`app_list.rs` | 新增：表头（30px、四列、点击排序、分界拖动）与虚拟滚动行（40px、选中态、tooltip） |
| `crates/uninstaller-app/src/ui/widgets/mod.rs`、`virtual_list.rs` | 新增：`show_rows` 虚拟滚动封装 |
| `crates/uninstaller-app/src/ui/detail_panel.rs` | 新增：0/1/多选三种详情形态（`app-version`、`app-source-key`） |
| `crates/uninstaller-app/src/ui/group_switcher.rs`、`status_bar.rs` | 新增：四分组带计数、统计 + `app-version-footer` |
| `crates/uninstaller-app/src/ui/banner.rs`、`fonts.rs`、`format.rs`、`mod.rs` | 新增：`permission-banner`、CJK/符号字体回退、格式化助手 |
| `crates/uninstaller-app/src/ui/tests_ui.rs` | 新增：7 个 kittest 用例（含 `HARNESS_LOCK` 串行化） |
| `crates/uninstaller-app/src/app.rs`、`main.rs`、`version.rs`、`test_fixture.rs` | 修改/新增：装字体与能力探测、首帧扫描、窗口尺寸、版本与页脚文本 |
| `crates/uninstaller-app/src/state/{mod,app_state,view_cache,scan_bridge}.rs` | 新增：`AppState` 视图状态与真实注册表扫描桥 |
| `crates/uninstaller-platform/src/capabilities/probe.rs` | 修复：`restart_manager_session_available` 会话键缓冲区改 `[0u16; 33]`（堆越界写） |
| `crates/uninstaller-platform/src/registry/installer_products.rs` | 修复：`read_property` 先探测长度再精确分配，判定接受 `ERROR_SUCCESS` 与 `ERROR_MORE_DATA` |
| `docs/TASKS.md` | 修改：T12 归档进 §3 已完成区（含判据实测），T11 状态更新为「core 与 UI 接线已闭合、仅配置落盘待 T13」 |
| `docs/STATE.md` | 修改：重写为 T12 轮（本文件） |
| `CHANGELOG.md` | 修改：`[Unreleased]` 增补 T12 新增/修复条目（不新增版本小节） |
| `README.md` | 修改：当前状态段（T12 已实现列表界面骨架，剩余 T13~T16） |

> `VERSION`、`README.md` 徽章/页脚、`CHANGELOG.md` 的 `[0.1.0]` 版本小节、`PROMPT.md` 均**未改动**（本轮不升版）；`docs/DATA-MODEL.md` 无变更；`scripts/build-matrix.ps1` 的 MSVC 环境注入改动属并行工作，未纳入本轮提交。
