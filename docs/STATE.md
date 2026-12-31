# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M1 工程落地**（`v0.2.0`，未发布）；阶段：架构师收尾轮（QA 验收后的文档缺陷修复）——工程师已完成 T01/T02/T03 并落盘 T07/T08 代码（`docs/TASKS.md` §3、§5），QA 已完成独立验收（源码 0 个 P1/0 个 Bug，「条件通过」，问题集中在文档口径），架构师本轮修复 P2-1~P3-5 六组文档缺陷 |
| 本轮日期 | 2026-12-31 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | 已完成（文档基线已交付；本轮未升产品版本，`VERSION` 仍为 `0.1.0`） |
| M1 列表扫描 | v0.2.0 | **进行中**：工程骨架与 core 规则基座已落码（T07/T08 代码完成、判据部分受阻）；T01/T02/T03 已完成；T09~T16 未开始 |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度任务 T18~T22；`installer/installer.iss` 按 D12 随 M5 的 T21 落地） |

---

## 2. 本轮做了什么（2026-12-31：工程师落码 + 架构师文档收尾 + QA 验收后的文档缺陷修复）

1. **T01 工具链（已完成，移入 `docs/TASKS.md` §3）**：新建 `rust-toolchain.toml`（`channel = "1.99"`、`components = ["rustfmt", "clippy", "rust-src"]`、`targets = ["x86_64-pc-windows-msvc", "i686-pc-windows-msvc"]`、`profile = "minimal"`），根 `Cargo.toml` 写 `rust-version = "1.99"`。本机安装 1.99 工具链（`1.99-x86_64-pc-windows-gnu`，含 rustfmt/clippy/rust-src/rust-mingw/rust-std(i686-msvc, x86_64-gnu, x86_64-msvc)/llvm-tools-preview）与 `i686-pc-windows-msvc` 目标。实测：仓库内 `rustup show active-toolchain` → `1.99-x86_64-pc-windows-gnu (overridden by 'E:\Github\rust-uninstaller\rust-toolchain.toml')`。
2. **T02 门禁工具（已完成，移入 `docs/TASKS.md` §3）**：`cargo install --locked cargo-llvm-cov cargo-deny cargo-audit` **失败**（`error: error calling dlltool 'dlltool.exe': program not found` → `error: could not compile windows-sys (lib)`，`INSTALL_EXIT=101`；gnu host 无 binutils、msvc 缺 Windows SDK）。改用 GitHub Release 预编译二进制装入 `~/.cargo/bin`：`cargo-llvm-cov 0.9.4`、`cargo-deny 0.22.3`、`cargo-audit 0.23.0`、`cargo-cyclonedx 0.5.10`（四条 `--version` 均返回版本号）。为此修 `deny.toml`（白名单补 `OFL-1.1`、`Ubuntu-font-1.0`，来自 `epaint_default_fonts`）与三处 path 依赖补 `version = "0.1.0"`（消 wildcard 拒绝）。实测 `cargo deny --offline check` → `advisories ok, bans ok, licenses ok, sources ok`（退出 0）；`cargo audit --no-fetch --db ~/.cargo/advisory-dbs/advisory-db-3157b0e258782691` → 退出 0，4 条 `unmaintained` 告警（paste、zbus_names、zvariant、zvariant_derive，无漏洞告警）。覆盖率实测受阻（见 §3 第 2 条）已按 `docs/QA-PLAN.md` §3.2 降级顺序 ③ 回写 `docs/QA-PLAN.md` §3.2 与 `docs/ARCHITECTURE.md` §15.3。
3. **T03 `LICENSE`（已完成）**：仓库根 `LICENSE`（Apache-2.0 全文，版权行 `Copyright 2026 Sut`，204 行 / 11387 字节）；根与三 crate 的 `license = "Apache-2.0"`（`license.workspace = true`），与 `README.md` 许可节一致。
4. **T07 工作区与构建骨架（代码完成，判据受阻）**：根 `Cargo.toml`（三成员 + `exclude` driver、resolver 2、edition 2021、`[workspace.package]` 0.1.0/1.99/Apache-2.0、`[workspace.lints]`、`[workspace.dependencies]` 按 §15.1 锁定、`[profile.release]`）、`.cargo/config.toml`（msvc `+crt-static`）、`deny.toml`、三 crate `Cargo.toml`、`crates/uninstaller-app/build.rs`（198 行：读根 `VERSION` 与 `CARGO_PKG_VERSION` 比对 → 不一致 panic；build 号优先 `BUILD_ID` 否则 UTC `yymmddhhmm`；注入 `APP_VERSION`/`APP_BUILD_ID` 只注入不回写；B5 互斥 feature panic；生成 `resources/app.rc`（已 ignore）并经 `embed-resource` 嵌入，缺 `rc.exe`/`windres` 时 `catch_unwind` 优雅跳过并打印 `cargo:warning`）、`resources/app.manifest`（`requireAdministrator`）、`resources/app.portable.manifest`（`asInvoker`）、自研最小合法 `assets/app.ico`（16/32/48 BMP + 256 PNG，17358 字节）。
5. **T08 core 规则基座（代码完成，覆盖率判据受阻）**：`crates/uninstaller-core` 50 个源文件（共 5407 行，单文件最大 200 行 `provider.rs`，`#![forbid(unsafe_code)]`），含 `types`（数据模型与 `AppConfig`）、`errors`（`ErrorCode{stable,raw}` 稳定码两段式 `<域>.<状态>` + `CoreError` 分派 + 关联常量）、`i18n`（`Locale`/`LanguageSelection`/`validate_language`/`resolve_language`，`config.language_invalid`）、`config`（`parse_config_json`：默认值 + patch 合并、schema 版本、枚举校验回退、`telemetry.enabled` 强制 false）、`policy`（`SafePath`/`SafeRegKey`/`ProtectedRules`/`ExclusionRules`/`RiskInput`/`classify` 六规则/`PolicyGateway`）、`search`（`normalize_name`/去重指纹/模糊匹配/过滤排序）、`db`（`DbSink`/`DbRequest`/`DbReply`/`NullDbSink`）、`provider`（§7.1 全部 trait 逐字签名 + 记录类型 + `FakePlatformProvider`）；单测 **61 个**，`cargo test -p uninstaller-core` → `61 passed; 0 failed`。
6. **platform / app 最小骨架**：`uninstaller-platform`（`lib.rs`：`#![deny(clippy::undocumented_unsafe_blocks)]`、`map_win32_error`、`test-support` 透传 `FakePlatformProvider`；`windows_impl.rs`：`SystemClock`、`WindowsProvider` 读环境变量构造 `SystemPaths`、`capabilities()` 仅 `registry_uninstall=true`，T09 补探测）；`uninstaller-app`（`src/main.rs`，eframe 0.38.1 `App::ui`，`APP_VERSION`/`APP_BUILD_ID` 页脚 `V{ver}· build {id}`，最小骨架不含 M1 UI）。
7. **自检命令与真实输出**（除注明外均在 `RUSTUP_TOOLCHAIN=1.99-x86_64-pc-windows-gnu RUSTFLAGS="-C linker=rust-lld"` 下执行）：

```text
cargo fmt --all -- --check                               → FMT_EXIT=0
cargo clippy --workspace --all-targets -- -D warnings    → CLIPPY_EXIT=0（仅 build.rs 的 cargo:warning：资源编译已跳过（missing compiler: windres））
cargo check -p uninstaller-core --all-targets            → 退出 0
cargo test -p uninstaller-core                           → test result: ok. 61 passed; 0 failed
cargo metadata --no-deps                                 → 退出 0（uninstaller-core/platform/app 均 0.1.0；app bin rust-uninstaller + build-script）
cargo check -p uninstaller-platform --all-targets        → 通过
cargo check -p uninstaller-app                           → 通过（资源编译跳过 warning）
cargo check -p uninstaller-app --features manifest-installed,manifest-portable → 退出 101（crates/uninstaller-app/build.rs:51 panic「feature manifest-installed 与 manifest-portable 互斥，禁止同时开启（B5）」，B5 反向用例成立）
B6 反向用例（临时改 VERSION 为 0.1.1）                    → 退出 101（crates/uninstaller-app/build.rs:36 panic「VERSION(0.1.1) 与 CARGO_PKG_VERSION(0.1.0) 不一致」，随后已恢复 VERSION=0.1.0）
cargo deny --offline check                               → 退出 0：advisories ok, bans ok, licenses ok, sources ok
cargo audit --no-fetch --db <本机 advisory 缓存>         → 退出 0：4 allowed warnings（unmaintained）
cargo llvm-cov -p uninstaller-core                       → 退出 101：error[E0463]: can't find crate for `profiler_builtins`
cargo test --workspace                                   → 退出 101：error: error calling dlltool 'dlltool.exe': program not found（windows-result/windows-strings/windows-core 编译失败）
```

8. **未改动**：`VERSION`（仍 `0.1.0`）、README 版本徽章/页脚（`V0.1.0· build 2612301639`）、`CHANGELOG.md` 的 `[0.1.0]` 版本小节、`PROMPT.md`；未提交 git（由主理人统一提交）。
9. **架构师文档收尾（2026-12-31，只改文档、不碰代码、未提交 git）**：计数统一为 `docs/` 16 份 / 全仓库 Markdown 20 份 / 工作树 89 个文件（`git ls-files` 81 + 本轮新增 8 个），`README.md`「仓库结构」重画为逐文件 89 文件树（自检一一对应，0 缺失 0 虚构），`docs/PROJECT-KICKOFF.md` §4.1 按「文档侧 23 + 工程侧 66」重列交付物基线、§8.2 B 换为已落码工程目录树、§3.1/§6.2/§8.1/§8.2/§8.4 同步，`.github/CONTRIBUTING.md` §10 计数事实与 §12 许可状态同步，`docs/IMPLEMENTATION-SPEC.md` §0/§6/§8/§9.1/§10.2 同步；裁定回写：`norm()` 不做完整 NFKC（边界见 `docs/ARCHITECTURE.md` §15.4 与 `docs/IMPLEMENTATION-SPEC.md` §8.2）、SBOM 归档 `/reports/sbom/<crate>.cdx.json`（`docs/IMPLEMENTATION-SPEC.md` §6.3、`docs/QA-PLAN.md` §3.2 GATE-08 行）、本轮不升版、依赖偏差（`egui_kittest` feature `["eframe"]`、edition 2021 + resolver 2、精确小版本 + `Cargo.lock`、`deny.toml` 白名单）记入 `docs/ARCHITECTURE.md` §15.1/§15.4 与 `docs/IMPLEMENTATION-SPEC.md` §6.2；修正因 `docs/TASKS.md` 行数变化而失准的 `docs/TASKS.md:<行号>` 引用。
10. **架构师文档缺陷修复（2026-12-31，QA 独立验收后；只改文档、不碰代码、未提交 git）**：① 陈旧 M0 表述成组清除——`.github/CONTRIBUTING.md` §1 文档状态与「当前阶段」行、`docs/EXAMPLES.md` §0 与 §6 现状行、`docs/PROJECT-KICKOFF.md` §0 开工判定 / §3.2 阻塞原因（AC-01-1、AC-01-2、AC-13-1、AC-05-2、AC-05-4）/ §3.4 AC-05-2 行 / §4.3 构建产物与 `LICENSE` 行 / §7.2 B-03 / §7.3 R-03、R-05 / §8.3 A「明确不属于 M1」、`docs/CLI-REFERENCE.md` §1 交付状态行与 `docs/USER-GUIDE.md` 开头说明；② `docs/EXAMPLES.md` 去除已废除的 `/internal:apply-op`（D6），只保留现行 `/internal:pending-cleanup`（`docs/CLI-REFERENCE.md` §3.2），安全反例 7.4「正确做法」按 D6 改写；③ `docs/DATA-MODEL.md` 的 `norm(s)` 与 `docs/ARCHITECTURE.md` §15.4 逐字一致并注明完整 NFKC 本轮不做（`:1543`）、基准用例口径同步；④ D7 `partial_path` 落位（`risk >= caution`、默认 `selected:false` 由 T09/T10 在扫描阶段构造 `CleanupItem` 时写入，T08 不补字段）回写 `docs/IMPLEMENTATION-SPEC.md` §9.1/§10.2、`docs/ARCHITECTURE.md` §8.1、`docs/TASKS.md` T09/T10 与 §7 D7，对应 TC 待 QA 登记；⑤ `docs/PROJECT-KICKOFF.md` §7.2 九行补齐第 6 列（B-01~B-08、B-10）、`docs/QA-PLAN.md` ENV-15 补「用途」列（6 列）、B5/B6 panic 位置写为 `crates/uninstaller-app/build.rs:51` / `:36`；⑥ 环境叙述按实测校准（VS 2022 BuildTools `14.44.35207` + VS 18 Community `14.52.37025`、无 Windows SDK 10、PATH 无 `dlltool.exe`；默认环境 `cargo check --workspace` 退出 0，失败在 `cargo test --workspace` 与 `cargo build -p uninstaller-app`）并写明 GATE-04 覆盖率受阻未验证、延后到具备可插桩工具链的环境执行（`docs/ARCHITECTURE.md` §15.3、`docs/IMPLEMENTATION-SPEC.md` §6.5、`docs/TASKS.md` T08）。


---

## 3. 已知坑

1. **MSVC 链接不可用（阻塞 B1~B4 与 GATE-03 的 workspace 测试）**：本机 MSVC 工具集两套——VS 2022 BuildTools `14.44.35207`（`C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\`）与 VS 18 Community `14.52.37025`（`E:\Program Files\Microsoft Visual Studio\18\Community\VC\Tools\MSVC\`），均含 `link.exe`；但**无 Windows SDK 10**：`C:\Program Files (x86)\Windows Kits\` 下无 `10`，`8.1` 仅有 `References`（无 `Lib`/`bin`），故 `kernel32.lib`、`rc.exe`/`mt.exe` 均不存在，`x86_64-pc-windows-msvc` 无法链接；`i686-pc-windows-msvc` 仅有 std（无 32 位 host 链接器）。GNU host 工具链（`1.99-x86_64-pc-windows-gnu`，即默认环境 `rust-toolchain.toml` 选中的工具链）PATH 上无 `dlltool.exe`：**默认环境下 `cargo check --workspace` 实测退出 0**（`build.rs` 仅打印资源编译跳过 warning），失败发生在需要 `dlltool`/`link` 的环节——`cargo test --workspace` 在编译 `windows-result`/`windows-strings`/`windows-core` 时报 `error calling dlltool 'dlltool.exe': program not found`（退出 101），`cargo build -p uninstaller-app` 同样退出 101。**可行验证路径**：`RUSTUP_TOOLCHAIN=1.99-x86_64-pc-windows-gnu RUSTFLAGS="-C linker=rust-lld"` 可完成 `cargo check --workspace --all-targets`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test -p uninstaller-core`（core 无 Win32 依赖）。`rustlib/.../self-contained/dlltool.exe` 存在但缺 `as`，报 `CreateProcess`，不可用。
2. **覆盖率不可实测（GATE-04 降级 ③）**：`cargo llvm-cov -p uninstaller-core` → `error[E0463]: can't find crate for profiler_builtins`——`x86_64-pc-windows-gnu` 的 `rust-std` 不带 `profiler_builtins`（已装 `llvm-tools-preview` 仍缺）；`x86_64-pc-windows-msvc` 的 std 带该库但缺 SDK 不可链接。降级核验：T08 §15.4 哈希/规则单测逐条存在（中文名 + 空发布者、空白折叠等价、ProductCode 有/无、零宽字符），61 个单测全绿，无 `#[ignore]`；覆盖率数字须在带 Windows SDK 的机器或 CI 上由 `cargo llvm-cov -p uninstaller-core --fail-under-lines 80` 补测。已回写 `docs/QA-PLAN.md` §3.2、`docs/ARCHITECTURE.md` §15.3 与 `docs/TASKS.md` 的 T08 行。**覆盖率判据受阻未验证（E0463 profiler_builtins），延后到具备可插桩工具链的环境执行，不得记为通过**；缺口须在 T16 前由带 Windows SDK（或带 `profiler_builtins` 的 std）的环境补测。
3. **门禁工具的可用方式（非 cargo install）**：四个工具是 GitHub Release 预编译 `x86_64-pc-windows-msvc` 二进制，装在 `~/.cargo/bin`。本机 git 访问 `github.com` 拉 advisory-db 超时：`cargo deny` 须 `cargo deny --offline check`（`--offline` 是**全局**选项，写在 `check` 之前；advisory 缓存为 2026-12-14 `2aa72f0`）；`cargo audit` 须 `--no-fetch --db ~/.cargo/advisory-dbs/advisory-db-3157b0e258782691`（audit 默认要求 `~/.cargo/advisory-db` 本身是仓库根，而 cargo-deny 0.22.3 把它当 db 容器，**同一台机混用默认路径会冲突**；本轮已把有效缓存复制到 `~/.cargo/advisory-db/advisory-db-3157b0e258782691` 供 deny 离线使用）。CI 上需保证 advisory-db 可拉取。
4. **依赖版本/配置偏差（相对 `docs/ARCHITECTURE.md` §15.1/§15.3）**：① `egui_kittest` 的 feature 由文档的 `["accesskit"]` 改为 `["eframe"]`（0.38.1 无 `accesskit` feature）；② 工作区依赖写为精确小版本（`eframe 0.38.1`、`windows 0.101.0`、`winreg 0.56.0`、`rusqlite 0.44.0`、`muda 0.22.3` 等），语义与 §15.1 的大版本范围兼容并由 `Cargo.lock` 锁定；③ `edition = "2021"` + `resolver = "2"`（按 §15.3 模板，未采用任务提示中的 2024/3）；④ `sha2 = "0.10"`（解析 0.10.9）。
5. **`norm()` 未做完整 NFKC（已裁定，2026-12-31）**：`normalize_name` 实现「去零宽 → 全角转半角 → 去控制字符（含 `U+001F`）→ 折叠空白 → trim → 小写」，覆盖 §15.4 要求的单测用例；连字、带圈数字、半角片假名等兼容分解不覆盖。**架构师裁定：本轮不新增依赖、不做完整 NFKC**（§15.1 依赖表无 `unicode-normalization`，新增依赖须先过 GATE-06）；边界与依据已写入 `docs/ARCHITECTURE.md` §15.4 与 `docs/IMPLEMENTATION-SPEC.md` §8.2，后续如需完整 NFKC 须先登记依赖并回写两处。
6. **资源编译在无 SDK 环境被跳过**：`cargo check/build` 时 `build.rs` 打印 `cargo:warning=资源编译已跳过（embed-resource: compilation not attempted: missing compiler: windres）…`——图标与 manifest **未嵌入**当前产物，仅 chack 级别通过；B1~B4 发布构建须在带 Windows SDK 的环境重跑并校验 manifest 级别（`mt.exe`）。生成的 `resources/app.rc` 已加入 `.gitignore`（不入库）。
7. **`cargo test --workspace` 在本机不可执行**：见第 1 条；`uninstaller-platform`/`uninstaller-app` 的测试目前只到 `cargo check --all-targets`（测试代码已类型检查，未链接运行）。
8. **文档计数过期（已同步，2026-12-31）**：本轮新增 `Cargo.toml`/`Cargo.lock`/`LICENSE`/`rust-toolchain.toml`/三 crate 源码后，`docs/PROJECT-KICKOFF.md` 与 `README.md` 的仓库结构/计数已由架构师统一为 `docs/` 16 份、全仓库 Markdown 20 份、工作树 89 个文件（文档侧 23 + 工程侧 66）；`README.md`「仓库结构」为逐文件 89 文件树。后续新增文件须同轮同步该树与 §4.1 分项计数。
9. **`cargo cyclonedx` 仅验证版本（归档位置已裁定，2026-12-31）**：`cargo cyclonedx --version` 返回 `cargo-cyclonedx-cyclonedx 0.5.10`；未执行生成。**架构师裁定：SBOM 归档到 `/reports/sbom/<crate>.cdx.json`**（`/reports/` 已在 `.gitignore`，属长期产物，不入库）；已写入 `docs/IMPLEMENTATION-SPEC.md` §6.3 与 `docs/QA-PLAN.md` §3.2 的 GATE-08 行，接入 GATE-08 待 T16 前补齐。
10. **外部环境未验证（D11 延续）**：ENV-01~ENV-16 快照 VM、性能基准机、Win7 SP1 实机与 RDP 会话仍不可用；`installer/installer.iss` 按 D12 不随 M1（归 T21）。

---

## 4. 下一步

- **需主理人推进**：① 安装 Windows SDK（或提供带 SDK 的 Windows runner）解阻 B1~B4、`cargo test --workspace` 与 `cargo llvm-cov`；② 统一提交本轮改动（工程师代码 + 架构师文档，均未提交 git）；③ 决定 T07/T08 的环境判据是否先行放行、由 T09/T10 并行推进。（原 ②「`norm()` 是否新增 `unicode-normalization`」。③「指派同步计数」已由架构师本轮闭环：不新增依赖、不做完整 NFKC；计数已同步为 16/20/89。）
- **下一轮工程师任务**：`docs/TASKS.md` §5 第一条未完成且未被阻塞的任务 = **T09 platform 数据源与能力层**（`cargo check -p uninstaller-platform --target x86_64-pc-windows-msvc` 亦缺 SDK，需先解阻链路；T07/T08 仅余环境判据，是否先行开工 T09 由主理人裁决）。
- **下一轮验收**：在具备 SDK 的机器复跑 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo llvm-cov -p uninstaller-core --fail-under-lines 80`，并补 B1~B4 四条 release 构建与 sha256 归档。
- **版本**：本轮保持 `0.1.0` / `V0.1.0· build 2612301639` **不升版**；待 T16「M1 出口门禁」通过时统一升 `0.2.0`，并同步 `VERSION`、`README.md` 徽章与页脚、`CHANGELOG.md` 版本小节、全部文档信息表与 `Cargo.toml` 的 `[workspace.package].version`。

---

## 5. 本轮改动文件

| 文件 | 动作 / 行数 |
| --- | --- |
| `rust-toolchain.toml` | 新增（5 行）：1.99 + rustfmt/clippy/rust-src + 双 msvc target |
| `LICENSE` | 新增（204 行 / 11387 字节）：Apache-2.0 全文，`Copyright 2026 Sut` |
| `Cargo.toml` | 新增（110 行）：workspace、workspace.package、lints、workspace.dependencies、profile.release |
| `Cargo.lock` | 新增（锁定依赖版本，已随前序提交入库） |
| `.cargo/config.toml` | 新增（5 行）：msvc `+crt-static` |
| `deny.toml` | 新增（62 行）：advisories/licenses/bans/sources；本轮补 `OFL-1.1`、`Ubuntu-font-1.0` |
| `.gitignore` | 修改（47 行）：追加 `/resources/app.rc` |
| `resources/app.manifest`、`resources/app.portable.manifest` | 新增（36 / 34 行）：`requireAdministrator` / `asInvoker` 互斥清单 |
| `assets/app.ico` | 新增（自研最小合法 ICO：16/32/48 BMP + 256 PNG，17358 字节） |
| `crates/uninstaller-core/Cargo.toml` | 新增（22 行）：serde/serde_json/thiserror/tracing/sha2 + `test-support` feature |
| `crates/uninstaller-core/src/**`（50 文件，共 5407 行，均 ≤200 行） | 新增：`lib.rs`(32)、`version.rs`(13)、`types/*`(12 文件 1045)、`errors/*`(4 文件 408)、`i18n/*`(2 文件 222)、`config/*`(2 文件 297)、`policy/*`(13 文件 1423)、`search/*`(7 文件 751)、`db/mod.rs`(138)、`provider*`(7 文件 1078) |
| `crates/uninstaller-platform/Cargo.toml` | 新增（23 行）：依赖 uninstaller-core/windows/windows-core/windows-future/winreg/image |
| `crates/uninstaller-platform/src/lib.rs`、`windows_impl.rs` | 新增（60 / 118 行）：`map_win32_error`、`SystemClock`、`WindowsProvider` 骨架 |
| `crates/uninstaller-app/Cargo.toml` | 新增（43 行）：bin `rust-uninstaller`、`build = "build.rs"`、features 与依赖 |
| `crates/uninstaller-app/build.rs` | 新增（198 行）：版本比对、build 号注入、B5 互斥、rc 生成与优雅降级嵌入 |
| `crates/uninstaller-app/src/main.rs` | 新增（68 行）：eframe 最小骨架与版本页脚 |
| `docs/TASKS.md` | 修改：T01/T02/T03 移入 §3 已完成区，§4 标注无待执行项，T07/T08 状态改「受阻」+卡点，§7 D2/D3/D4 补落地记录；§3 归档规则下补当前计数口径、§8 红线 1/3 标注 M0 已过与不升版 |
| `docs/QA-PLAN.md` | 修改：§3.2 工具缺失处置段追加工程师实测记录（不增行号）；§3.2 GATE-08 行补 SBOM 归档位置 `/reports/sbom/<crate>.cdx.json` |
| `docs/ARCHITECTURE.md` | 修改：§15.3 工具缺失降级段追加工程师实测记录（不增行号）；§15.1 依赖落地记录（`egui_kittest` `["eframe"]`、精确小版本 + `Cargo.lock`、`deny.toml` 白名单）、§15.4 `norm()` 边界裁定 |
| `CHANGELOG.md` | 修改：`[Unreleased]` 增补本轮工程骨架与源码条目；`[Unreleased]` 补记计数对齐、结构树与三项裁定（版本小节不变） |
| `docs/STATE.md` | 修改：本轮状态（工程师轮 + 架构师收尾轮，本文件） |
| `README.md` | 修改（架构师收尾）：版本/状态说明、文档索引计数、仓库结构重画为逐文件 89 文件树、许可与前置条件同步 |
| `docs/PROJECT-KICKOFF.md` | 修改（架构师收尾）：§0/§3.1/§4.1/§6.2/§8.1/§8.2/§8.4 的计数（16/20/89）与工程目录树、M1 落码与受阻状态 |
| `.github/CONTRIBUTING.md` | 修改（架构师收尾）：§6 版本规则（本轮不升版、T16 后升 0.2.0）、§10 计数事实、§12 许可状态 |
| `docs/IMPLEMENTATION-SPEC.md` | 修改（架构师收尾）：§0 当前仓库状态、§6.2 依赖偏差、§6.3 SBOM 位置、§8.2 归一化口径、§9.1 T01~T03 状态、§10.2 阻塞与环境行、`docs/TASKS.md` 行号引用重映射 |
| `docs/{ARCHITECTURE,DATA-MODEL,QA-PLAN,UI-UX-SPEC,API-REFERENCE,EXAMPLES,FAQ}.md` | 修改（架构师收尾）：文档状态行/现状表述由「M0 阶段，仅文档 / 当前无源码」更新为 M1 首批落码现状 |
| `.github/CONTRIBUTING.md` | 修改（QA 缺陷修复轮）：§1 文档状态与「当前阶段」行由 M0 表述改为 M1 落码现状 |
| `docs/EXAMPLES.md` | 修改（QA 缺陷修复轮）：§0 现状行、§6 现状行、§3 内部参数条（去除已废除的 `/internal:apply-op`）、§7 安全反例 7.4 按 D6 改写 |
| `docs/PROJECT-KICKOFF.md` | 修改（QA 缺陷修复轮）：§0 开工判定、§3.2 阻塞原因 5 行（含 AC-05-4）、§3.4 AC-05-2 行、§4.3 两条、§7.2 B-03 与九行补第 6 列、§7.3 R-03/R-05、§8.3 A「明确不属于 M1」 |
| `docs/DATA-MODEL.md` | 修改（QA 缺陷修复轮）：§2 的 `norm(s)` 与 `docs/ARCHITECTURE.md` §15.4 逐字一致 + NFKC 裁定引用、基准用例口径补注 |
| `docs/CLI-REFERENCE.md` | 修改（QA 缺陷修复轮）：§1 交付状态行由「无 Rust 源码与可执行文件」改为 M1 落码现状 |
| `docs/USER-GUIDE.md` | 修改（QA 缺陷修复轮）：开头说明由「文档基线，尚无 Rust 源码」改为 M1 首批落码现状 |
| `docs/QA-PLAN.md` | 修改（QA 缺陷修复轮）：ENV-15 行补「用途」列（6 列） |
| `docs/TASKS.md` | 修改（QA 缺陷修复轮）：T07 的 B5/B6 panic 路径与默认环境 check 结论、T08 覆盖率「延后…不得记为通过」、T09/T10 与 §7 D7 的 `partial_path` 落位 |
| `docs/IMPLEMENTATION-SPEC.md` | 修改（QA 缺陷修复轮）：§6.5 环境实测三行与首批落码实测、§9.1 T09/T10、§10.2 D7 |
| `docs/ARCHITECTURE.md` | 修改（QA 缺陷修复轮）：§8.1 `partial_path` 落位、§15.3 环境实测与降级段、§15.4 `norm(s)` 逐字对齐 |
| `CHANGELOG.md` | 修改（QA 缺陷修复轮）：`[Unreleased]`「文档」类目增补本轮缺陷修复条目（版本小节不变） |

> `VERSION`、README 徽章/页脚、`CHANGELOG.md` 的 `[0.1.0]` 版本小节、`PROMPT.md` 均**未改动**（本轮不升版）；工程师的源码改动由工程师产出、架构师**未触碰任何代码文件**；本轮全部改动均未提交 git，待主理人统一提交。
