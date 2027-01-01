# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M1 工程落地**（`v0.2.0`，未发布）；阶段：工程师落码轮（T14）——简中文案 i18n 基线，并顺手闭合 T13 的右键菜单与 AC-03-3 断言；T09/T12/T13/T14 已完成，T07/T08/T10 代码完成、环境判据受阻未闭，T11 仅剩真机重启复跑，T15/T16 未开始 |
| 本轮日期 | 2027-01-01 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | 已完成（`VERSION` 仍为 `0.1.0`） |
| M1 列表扫描 | v0.2.0 | **进行中**：T01/T02/T03/T09/T12/T13/T14 已完成；T07/T08/T10 代码完成、覆盖率与 SQLite 判据受阻；T11 仅剩真机重启复跑；T15 需 ENV 快照 VM（D11）；T16 未开始 |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度 T18~T22；`installer/installer.iss` 按 D12 随 M5 的 T21 落地） |

> 已完成轮次归档（细节见 `CHANGELOG.md` `[Unreleased]`）：2027-01-01 工程师 T11 轮（core 搜索视图链路，`SEARCH_10K_P95_MS=13`）、T12 轮（egui 列表界面首屏可交互、app 22 passed）、T13 轮（四项跳转 / UAC 框架 / 配置落盘，app 30 passed）。

---

## 2. 本轮做了什么（2027-01-01：工程师落码 T14 i18n 基线）

1. **新增 i18n 基座 `crates/uninstaller-app/src/i18n/`**：`mod.rs` 提供 `t()`/`tf()`（`{0}`/`{1}` 位置占位符）、回退链查找与日志口径；`keys.rs` 集中登记全部键常量；`catalog_zh_cn.rs` 是唯一已审校词条表；`tests.rs` 为 7 个用例的守卫。
2. **口径严格对齐 `docs/ARCHITECTURE.md` §15.6**：键结构 `<域>.<对象>.<动作或状态>`，域前缀限定 `error.`/`log.`/`cleanup.reason.`/`dialog.`/`wizard.`/`btn.`/`label.`/`menu.`/`status.`/`hint.`/`banner.`/`tray.` 共 12 个；缺失词条沿 `[自身, zh-CN]` 回退链查找，命中非首选语言记 **Debug**，整链缺失才显示键名并记 **Warn**。
3. **界面文案全量迁移**：`ui/{shell,toolbar,filter_bar,banner,status_bar,detail_panel,format}.rs`、`ui/list/{app_list,row_menu,columns}.rs`、`state/{actions,config_io,scan_bridge}.rs` 不再有硬编码中文；`actions::Plan::Missing` 改为携带**键**而非成品文案，`execute` 时再取词条（判定层保持纯函数）。
4. **#1 归并域前缀**：原先自造的 `filter.*`/`group.*` 键并入 `label.filter.*`/`label.group.*`，避免出现 12 个固定域之外的键（单测遍历全部键校验）。
5. **配置语言校验闭环（AC-09-1）**：`state/config_io.rs` 的 `load_config` 遍历 core `ParsedConfig.issues`，按 `ConfigIssue.level` 记日志；命中 `config.language_invalid` 时状态栏提示「语言值非法，已回退 zh-CN」。新增单测 `invalid_language_falls_back_to_zh_cn_with_hint`（`{"language":"zh-cn"}` → 回 `ZhCn` + 提示）。
6. **顺手闭合 T13 两项**：① 列表行右键菜单 `ui/list/row_menu.rs`（四项跳转与详情面板按钮、快捷键共用 `actions::Jump`，只读时注册表项置灰 + 原因 tooltip）；② kittest 新增 `detail_fields_match_data_source_and_mark_estimated_size`（AC-03-3：`app-version` 等于数据源版本、发布者/安装路径实渲染、估算大小带 `≈`）。
7. **判据实测**（三件套环境变量 + `.tmp/dlltool` 入 PATH）：

```text
A1 cargo test -p uninstaller-app -- --test-threads=1 → 39 passed / 0 failed（上轮 30 + i18n 7 + AC-03-3 1 + config_io 语言 1）
A2 cargo test -p uninstaller-platform                  → 15 passed / 0 failed（未回归）
A3 cargo test -p uninstaller-core                      → 90 passed / 0 failed（未回归）
A4 cargo fmt --all -- --check                          → 退出 0
A5 cargo clippy --workspace --all-targets -- -D warnings → 退出 0
A6 cargo build -p uninstaller-app + 客户区截图          → 1100×720 首屏正常（菜单 文件/操作/视图/工具/帮助、筛选 全部/Traced/最近安装、四列表头、353 行真实数据、页脚 Apps(353)/System(20)/Hidden(10)/Microsoft Store Apps(87) + 共 353 项 · 合计 28.3 GB + V0.1.0 · build 2701011259）
```

8. **未闭合项**：只读形态（便携版 `asInvoker`）的真机实测需 ENV 快照 VM（D11）；AC-02-3「重启后保持」仍只有 `state/config_io.rs` 单测，端到端重启未复跑；繁中/英文词条属 M5。
9. **未改动**：`VERSION`（`0.1.0`）、README 版本徽章与页脚、`CHANGELOG.md` 的 `[0.1.0]` 小节、`PROMPT.md`。M1 期间不升版，T16 门禁通过后统一升 `0.2.0`。

---

## 3. 已知坑

1. **eframe 0.38 只有 `App::ui(ui, frame)`，嵌套 `Panel` 不收缩父 `Ui`**：主轴分区一律用显式 `Rect` + `ui.scope_builder(UiBuilder::new().max_rect(r).layout(..))`，窗口底边取 `ui.clip_rect().bottom()`（`ui.max_rect().bottom()` 可能比真实客户区大）。
2. **`ui.allocate_ui_with_layout` 的流式推进不可依赖**：子 `Ui` 实占（`ScrollArea::auto_shrink(false,false)`）会让父游标逐帧下移；上一次全宽子 `Ui` 还会把 `ui.available_width()` 压到 0（页脚宽度 0、内容不可见且不报错）。页脚与列表都用绝对 `Rect`，宽度取 `max_rect().width()`。
3. **GUI 截图必须抓客户区**：`PrintWindow(..., 2)` 在本机会把标题栏算进去（约 31px），画面整体下移造成「页脚出屏」的误判；可行做法 `GetClientRect` + `ClientToScreen` + `Graphics.CopyFromScreen`，debug 版需等 10~15 秒再抓，必要时用像素扫描核对行位置。
4. **GNU 宿主需要 `dlltool.exe` + 配套 `as.exe`**：`.tmp/dlltool`（1 个 `dlltool.exe` + `as.exe` + 4 个 DLL）足以让 `cargo test -p uninstaller-platform` 链接通过；把整个 binutils 目录入 PATH 会引入 `windres`，反而让 `build.rs` 去编译 `resources/app.rc` 失败。
5. **`RmStartSession` 会话键固定 32 字符**：缓冲区必须 `≥ CCH_RM_SESSION_KEY + 1` 个 `u16`，否则静默写越界破坏堆（随机 `STATUS_HEAP_CORRUPTION`）。
6. **`%SystemDrive%` 不是绝对路径**：`C:` 在 Rust 语义下 `is_absolute()` 为假，凡用它拼路径前必须补 `\`（`windows_impl::drive_root()`）。
7. **egui 0.38 的右键菜单用 `Response::context_menu`**：`Popup::context_menu` 通过 memory 记录开合状态，必须在**同一响应每帧重建时**继续调用才能保持显示；列表行在 `show_rows` 里逐帧调用即可，虚拟滚动只渲染可视行，代价可忽略。
8. **i18n 键先归域再落词条**：`filter.*`/`group.*` 不属 §15.6 的 12 个固定域，一律写成 `label.filter.*`/`label.group.*`；新增文案前先想清域前缀，避免事后成批改名。
9. **`apps_cache` SQLite 端不可编译验证（阻塞 T10 的 B-04 运行判据）**：`--features sqlite` 下 `libsqlite3-sys` bundled 构建需 `cl.exe`，该 feature 默认关闭。
10. **MSVC 链接不可用**：两套 MSVC 工具集均无 Windows SDK 10，`x86_64-pc-windows-msvc` 不可链接；仅能 `cargo check`。
11. **覆盖率不可实测（GATE-04 降级 ③）**：`cargo llvm-cov` 报 `error[E0463]: can't find crate for profiler_builtins`，**不得记为通过**；T12~T14 新增的 `ui/**`、`state/**`、`i18n/**` 同样未纳入统计。
12. **kittest / app 测试口径**：`cargo test -p uninstaller-app` 既定 `-- --test-threads=1`；platform 侧测试可并行。
13. **文件行数红线**：`crates/uninstaller-core/src/provider.rs` 恰 200 行、`search/tests.rs` 186 行、`crates/uninstaller-app/src/i18n/catalog_zh_cn.rs` 逼近 200 行——再加词条前先按域拆分（§15.6 规则 6 允许 `catalog_zh_cn/<domain>.rs`）。
14. **外部环境未验证（D11）**：ENV-01~16 快照 VM、性能基准机、Win7 SP1 与 RDP 不可用；只读形态真机实测同样待 ENV 环境。

---

## 4. 下一步

- **需主理人**：① 确认 T09/T13/T14 归档（本轮已按归档规则移入 `docs/TASKS.md` §3）；② 是否安装 Windows SDK 解阻 `--features sqlite`、`cargo llvm-cov` 与 MSVC 链接（D11）。
- **需 QA**：T13/T14 独立验收——`state/actions.rs` 判定层 5 个单测、`state/config_io.rs` 4 个单测、i18n 7 个用例（键域合规、词条完整性、界面无硬编码中文的源码扫描）、右键菜单与详情按钮/快捷键的一致性；确认 AC-03-1/03-2/03-3 与 AC-09-1、AC-13-2/13-3 口径。
- **需架构师**：`docs/ARCHITECTURE.md` §15.1 补根 `Cargo.toml` 新增的 `Win32_UI_Shell` feature；`platform::shell`、`app::state::{actions,config_io}`、`app::i18n` 回写 §3/§9.1 模块表与 `docs/API-REFERENCE.md`；§15.6 可补一句「M1 只落 zh-CN 词条表，繁中/英文随 M5」。
- **下一轮工程师任务**：T15（Win7/RDP/GL 早检）受 ENV 快照 VM 阻塞，先在可用环境做 GL 早检的**代码落点**（GL < 2.0 独立错误界面 + 三项建议 + 保存日志），真机结论留 ENV 记录；随后准备 T16 出口门禁的自检清单。
- **版本**：保持 `0.1.0` / `V0.1.0· build 2612301639` **不升版**，T16 通过时统一升 `0.2.0`。

---

## 5. 本轮改动文件

| 文件 | 动作 |
| --- | --- |
| `crates/uninstaller-app/src/i18n/mod.rs` | 新增：`t`/`tf`/`t_in`、回退链与日志口径、`DOMAINS`/`is_valid_key`（测试期校验） |
| `crates/uninstaller-app/src/i18n/keys.rs` | 新增：全部键常量 + 测试用 `ALL` 清单 |
| `crates/uninstaller-app/src/i18n/catalog_zh_cn.rs` | 新增：简中词条表（`lookup`） |
| `crates/uninstaller-app/src/i18n/tests.rs` | 新增：7 个用例（键域/词条完整性/占位符/回退/界面无硬编码中文扫描） |
| `crates/uninstaller-app/src/main.rs` | 修改：挂出 `mod i18n` |
| `crates/uninstaller-app/src/ui/shell.rs` | 修改：菜单栏、状态提示与「关于」改用词条 |
| `crates/uninstaller-app/src/ui/toolbar.rs` | 修改：搜索 hint、筛选/排序下拉与按钮文案改词条 |
| `crates/uninstaller-app/src/ui/filter_bar.rs` | 修改：已选计数、搜索耗时、批量按钮与三态筛选改词条 |
| `crates/uninstaller-app/src/ui/banner.rs` | 修改：只读清单、提权按钮与失败提示改词条 |
| `crates/uninstaller-app/src/ui/status_bar.rs` | 修改：合计与估算文案改词条 |
| `crates/uninstaller-app/src/ui/detail_panel.rs` | 修改：字段标签、来源键复制、Traced 标记、多选汇总改词条 |
| `crates/uninstaller-app/src/ui/format.rs` | 修改：分组标签改词条 |
| `crates/uninstaller-app/src/ui/list/app_list.rs` | 修改：右键菜单接线（`context_menu` + `row_menu`）、空状态文案改词条 |
| `crates/uninstaller-app/src/ui/list/row_menu.rs` | 新增：列表行右键四项跳转菜单 |
| `crates/uninstaller-app/src/ui/list/mod.rs` | 修改：导出 `row_menu` |
| `crates/uninstaller-app/src/ui/list/columns.rs` | 修改：四列表头文案改词条 |
| `crates/uninstaller-app/src/state/actions.rs` | 修改：`label`/`short_label` 与判定/执行文案改词条（`Plan::Missing` 携带键） |
| `crates/uninstaller-app/src/state/config_io.rs` | 修改：按 `ConfigIssue.level` 记日志、语言非法提示与写失败文案改词条（+1 单测） |
| `crates/uninstaller-app/src/state/scan_bridge.rs` | 修改：扫描完成/未完成状态改词条 |
| `crates/uninstaller-app/src/ui/tests_ui.rs` | 修改：新增 AC-03-3 断言用例 |
| `docs/TASKS.md` | 修改：T09/T13/T14 移入 §3 已完成区，T11 备注配置落盘已闭合 |
| `docs/STATE.md` | 修改：重写为 T14 轮（本文件） |
| `CHANGELOG.md` | 修改：`[Unreleased]` 增补 T14 与右键菜单、AC-03-3 条目；修正 T12/T09 条目粘连与重复 |

> `VERSION`、README 徽章/页脚、`CHANGELOG.md` 的 `[0.1.0]` 小节、`PROMPT.md` 未改动；`docs/DATA-MODEL.md` 无变更。
