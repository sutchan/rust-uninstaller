# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M1 工程落地**（`v0.2.0`，未发布）；阶段：工程师落码轮（T13）——四项跳转、权限框架与配置落盘；T01/T02/T03/T09/T12 已完成，T07/T08/T10 代码完成、环境判据受阻未闭，T11 待写盘实测确认，T13 进行中，T14~T16 未开始 |
| 本轮日期 | 2027-01-01 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | 已完成（`VERSION` 仍为 `0.1.0`） |
| M1 列表扫描 | v0.2.0 | **进行中**：T01/T02/T03 已完成；**T09 本轮解阻并完成**（`cargo test -p uninstaller-platform` 15 passed）；**T12 已完成**；T13 进行中（四项跳转/权限框架/配置落盘已落码）；T07/T08/T10 代码完成、覆盖率与 SQLite 判据受阻；T14~T16 未开始 |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度 T18~T22；`installer/installer.iss` 按 D12 随 M5 的 T21 落地） |

> 已完成轮次归档（细节见 `CHANGELOG.md` `[Unreleased]`）：2027-01-01 工程师 T11 轮（core 搜索视图链路，`SEARCH_10K_P95_MS=13`）与 T12 轮（egui 列表界面，`cargo run` 首屏可交互、app 22 passed）。

---

## 2. 本轮做了什么（2027-01-01：工程师落码 T13 四项跳转、权限框架与配置落盘）

1. **平台跳转层 `crates/uninstaller-platform/src/shell.rs`（新增）**：`open_url`/`open_folder`/`open_registry`/`relaunch_elevated` 全部经 `ShellExecuteW`（不拼 `cmd /c`，防命令注入）；失败码映射沿用 `ACCESS_DENIED → op.access_denied`、`FNF → op.not_found`、`runas` 下的 `5` → `op.cancelled`；纯逻辑（`is_allowed_url` 仅 `http`/`https`、`registry_display_path` 补 `Computer\`、`google_query_url` 百分号编码）单独成函数并带 3 个单测。
2. **动作判定层 `crates/uninstaller-app/src/state/actions.rs`（新增）**：`Jump{Registry,Folder,Website,Google}` + `resolve`（纯判定：只读拦截、缺数据、URL 方案校验）+ `execute`（落 Win32，失败降级为复制来源键/路径/链接）+ `run`（写状态栏 + 剪贴板）。详情面板按钮与 Ctrl+R/E/W/G 共用同一枚举，口径不分叉。
3. **详情面板与快捷键接线**：`ui/detail_panel.rs` 单选态新增四项跳转按钮（只读时注册表按钮置灰 + tooltip 原因）；`ui/shell.rs` 在无输入焦点时消费 `Ctrl+R/E/W/G`。
4. **权限框架 `ui/banner.rs` + `startup-elevation-flow`**：横幅在 `read_only` 时列出只读清单，提权按钮走 `runas` 重启；成功即退出本实例（避免双实例扫描同一数据根），失败（含用户取消 UAC）只写状态栏与 `tracing::warn!`，不弹模态、不循环提权（D5 方案 A / AC-13-3）。
5. **配置落盘 `crates/uninstaller-app/src/state/config_io.rs`（新增）**：`<data_root>/config.json` 读取复用 core `parse_config_json`（默认值 + patch 合并、schema 校验、枚举回退），写入用「临时文件 + rename」；文件缺失静默用默认值、解析失败回退默认并在状态栏提示稳定错误码。`UiApp::on_exit` 先 `view.persist_into(&mut config)` 再落盘，收口 AC-02-3「排序字段/方向/列宽重启后保持」。
6. **两处真实缺陷修复**：① `%SystemDrive%` 为 `C:` 形态，`PathBuf::is_absolute()` 为假，导致 `docs/QA-PLAN.md:92` 的 L2 共享断言与 platform 单测失败——新增 `drive_root()` 补根分隔符；② 根 `Cargo.toml` 的 `windows` feature 补 `Win32_UI_Shell`（`ShellExecuteW`）。
7. **判据实测**（三件套环境变量 + `.tmp/dlltool` 入 PATH）：

```text
A1 cargo test -p uninstaller-platform            → 15 passed / 0 failed（本轮首次可运行；T09 解阻）
A2 cargo test -p uninstaller-app -- --test-threads=1 → 30 passed / 0 failed（原 22 + 新增 8：actions 5、config_io 3）
A3 cargo test -p uninstaller-core                → 90 passed / 0 failed（未回归）
A4 cargo fmt --all -- --check                    → 退出 0
A5 cargo clippy --workspace --all-targets -- -D warnings → 退出 0
A6 cargo run -p uninstaller-app（debug）          → 首屏正常（1100×720：菜单/工具栏/筛选栏/四列表头/353 行真实数据/页脚 Apps·System·Hidden·Store + 共 353 项 · 合计 28.3 GB + V0.1.0 · build 270101225）
```

8. **未闭合项**：右键上下文菜单的四项跳转入口；`app-detail-panel` 的 AC-03-3 kittest 断言；只读形态（便携版 `asInvoker`）的真机实测需 ENV 快照 VM（D11）；AC-02-3 的「重启后保持」仅经 `state/config_io.rs` 单测验证，端到端重启未在真机复跑。
9. **未改动**：`VERSION`（`0.1.0`）、README 版本徽章与页脚、`CHANGELOG.md` 的 `[0.1.0]` 小节、`PROMPT.md`。M1 期间不升版，T16 门禁通过后统一升 `0.2.0`。

---

## 3. 已知坑

1. **eframe 0.38 只有 `App::ui(ui, frame)`，嵌套 `Panel` 不收缩父 `Ui`**：主轴分区一律用显式 `Rect` + `ui.scope_builder(UiBuilder::new().max_rect(r).layout(..))`，窗口底边取 `ui.clip_rect().bottom()`（`ui.max_rect().bottom()` 可能比真实客户区大）。
2. **`ui.allocate_ui_with_layout` 的流式推进不可依赖**：子 `Ui` 实占（`ScrollArea::auto_shrink(false,false)`）会让父游标逐帧下移；上一次全宽子 `Ui` 还会把 `ui.available_width()` 压到 0（页脚宽度 0、内容不可见且不报错）。页脚与列表都用绝对 `Rect`，宽度取 `max_rect().width()`。
3. **GUI 截图必须抓客户区**：`PrintWindow(..., 2)` 在本机会把标题栏算进去（约 31px），画面整体下移造成「页脚出屏」的误判；可行做法 `GetClientRect` + `ClientToScreen` + `Graphics.CopyFromScreen`，debug 版需等 10~15 秒再抓，必要时用像素扫描核对行位置。
4. **GNU 宿主需要 `dlltool.exe` + 配套 `as.exe`（本轮再次验证）**：`.tmp/dlltool`（1 个 `dlltool.exe` + `as.exe` + 4 个 DLL）足以让 `cargo test -p uninstaller-platform` 链接通过；把整个 binutils 目录入 PATH 会引入 `windres`，反而让 `build.rs` 去编译 `resources/app.rc` 失败。**这条同时解掉了 T09 的 L2 契约测试卡点**。
5. **`RmStartSession` 会话键固定 32 字符**：缓冲区必须 `≥ CCH_RM_SESSION_KEY + 1` 个 `u16`，否则静默写越界破坏堆（随机 `STATUS_HEAP_CORRUPTION`）。
6. **`%SystemDrive%` 不是绝对路径（本轮修复）**：`C:` 在 Rust 语义下 `is_absolute()` 为假，凡用它拼路径前必须补 `\`。
7. **`apps_cache` SQLite 端不可编译验证（延续，阻塞 T10 的 B-04 运行判据）**：`--features sqlite` 下 `libsqlite3-sys` bundled 构建需 `cl.exe`，该 feature 默认关闭。
8. **MSVC 链接不可用（延续）**：两套 MSVC 工具集均无 Windows SDK 10，`x86_64-pc-windows-msvc` 不可链接；仅能 `cargo check`。
9. **覆盖率不可实测（GATE-04 降级 ③，延续）**：`cargo llvm-cov` 报 `error[E0463]: can't find crate for profiler_builtins`，**不得记为通过**；T12/T13 新增的 `ui/**`、`state/**` 同样未纳入统计。
10. **kittest / app 测试口径**：`cargo test -p uninstaller-app` 既定 `-- --test-threads=1`；platform 侧测试可并行。
11. **文件行数红线**：`crates/uninstaller-core/src/provider.rs` 恰 200 行、`search/tests.rs` 186 行、`search/view.rs` 152 行、`crates/uninstaller-app/src/ui/shell.rs` 逼近 200 行——加内容前先拆分。
12. **外部环境未验证（D11 延续）**：ENV-01~16 快照 VM、性能基准机、Win7 SP1 与 RDP 不可用；只读形态（便携版 `asInvoker`）真机实测同样待 ENV 环境。

---

## 4. 下一步

- **需主理人**：① 确认 T09 归档（本轮只改状态为已完成，未搬行）；② 安装 Windows SDK 解阻 `--features sqlite`、`cargo llvm-cov` 与 MSVC 链接。
- **需 QA**：T13 独立验收（`state/actions.rs` 判定层 5 个单测、`state/config_io.rs` 3 个单测、详情面板按钮与 Ctrl+R/E/W/G 的一致性），并确认 AC-03-1/03-2 与 AC-13-2/13-3 的口径。
- **需架构师**：`docs/ARCHITECTURE.md` §15.1 需补根 `Cargo.toml` 新增 `Win32_UI_Shell` feature；`platform::shell` 与 `app::state::{actions,config_io}` 需回写 §3/§9.1 模块表与 `docs/API-REFERENCE.md`。
- **下一轮工程师任务**：继续 T13 剩余项（右键上下文菜单四项跳转、`app-detail-panel` 的 AC-03-3 kittest 断言、只读形态实测记录），然后进 T14 简中文案 i18n 基线。
- **版本**：保持 `0.1.0` / `V0.1.0· build 2612301639` **不升版**，T16 通过时统一升 `0.2.0`。

---

## 5. 本轮改动文件

| 文件 | 动作 |
| --- | --- |
| `crates/uninstaller-platform/src/shell.rs` | 新增：`open_url`/`open_folder`/`open_registry`/`relaunch_elevated` + 3 个纯逻辑单测 |
| `crates/uninstaller-platform/src/lib.rs` | 修改：挂出 `pub mod shell` |
| `crates/uninstaller-platform/src/windows_impl.rs` | 修复：`drive_root()` 把 `%SystemDrive%` 的 `C:` 补成 `C:\` |
| `crates/uninstaller-app/src/state/actions.rs` | 新增：`Jump`/`resolve`/`execute`/`run` + 5 个单测 |
| `crates/uninstaller-app/src/state/config_io.rs` | 新增：`load_config`/`save_config`/`config_path` + 3 个单测 |
| `crates/uninstaller-app/src/state/mod.rs` | 修改：导出 `actions`、`load_config`/`save_config` |
| `crates/uninstaller-app/src/app.rs` | 修改：读配置构造首帧、`on_exit` 落盘 |
| `crates/uninstaller-app/src/ui/shell.rs` | 修改：Ctrl+R/E/W/G 接四项跳转 |
| `crates/uninstaller-app/src/ui/detail_panel.rs` | 修改：单选态四项跳转按钮（只读置灰） |
| `crates/uninstaller-app/src/ui/banner.rs` | 修改：`startup-elevation-flow` 提权入口 + 取消 UAC 处理 |
| `Cargo.toml` | 修改：`windows` feature 增列 `Win32_UI_Shell` |
| `docs/TASKS.md` | 修改：T09 改已完成并写明解阻证据，T13 改进行中并写明已完成/未闭合项 |
| `docs/STATE.md` | 修改：重写为 T13 轮（本文件） |
| `CHANGELOG.md` | 修改：`[Unreleased]` 增补 T13 条目 |

> `VERSION`、README 徽章/页脚、`CHANGELOG.md` 的 `[0.1.0]` 小节、`PROMPT.md` 未改动；`docs/DATA-MODEL.md` 无变更。
