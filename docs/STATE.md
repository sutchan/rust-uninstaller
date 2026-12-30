# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M0 文档基线**（`v0.1.0`）；阶段：首轮初始化完成（`docs/TASKS.md`、`docs/STATE.md` 已落盘） |
| 本轮日期 | 2026-12-30 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | **进行中**（本轮完成首轮初始化与任务清单落盘，见 §2） |
| M1 列表扫描 | v0.2.0 | 未开始（T01~T16 待执行，其中 T01/T02/T03/T05 受阻待裁决） |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度任务 T18~T22） |

---

## 2. 本轮做了什么（2026-12-30）

1. **只读基线检查**（`PROMPT.md` §7.1 的 V1~V5，实测结论）：
   - V1 `git status --porcelain`：基线干净（提交前为空，本轮改动文件见表尾）。
   - V2 版本三处一致：`VERSION`=`0.1.0`；`README.md` 徽章命中 1 处、页脚 `V0.1.0· build 2612301639`；`CHANGELOG.md` 含 `## [0.1.0] - 2026-12-30`。
   - V3 文档清单：初始化前 `docs/` 共 13 份（含 `docs/PROJECT-KICKOFF.md`），本轮新增 2 份后为 **15 份**，与 `README.md` 文档索引一致。
   - V4 占位符巡查：命中 8 处，均为条文/清单的字面提及（`docs/PROJECT-KICKOFF.md:282,296,408,496`、`docs/ROADMAP.md:121`、`.github/CONTRIBUTING.md:208,217,227`），无真实占位符。
   - V5 工具链：`cargo 1.99.0 (5f94df478 2026-08-27)`、`rustc 1.99.0 (b940084d7 2026-09-28)`、`git version 2.56.1.windows.1`。
2. **用户裁决落记录**：D1 = **B**（一次性拆 M0~M6 全量清单：M1 细粒度 T01~T16、M2~M6 粗粒度 T18~T22）；D9 = **不改 `PROMPT.md`**，基线漂移只记入本文件「已知坑」；M0 期版本号与 build 号由主理人统一，不逐次升 patch（`.github/CONTRIBUTING.md:205`）。
3. **落盘**：新建 `docs/TASKS.md`（唯一任务清单，含 T17「M0 收口」已完成区与 D1~D12 待裁决登记）、本文件；同步 `README.md` 文档索引与仓库结构（`docs/` 13 → 15 份，补「执行约定」状态口径）；`CHANGELOG.md` `[Unreleased]` 的「文档」类目补记。
4. **未改动**：`PROMPT.md`、`docs/PROJECT-KICKOFF.md`、`VERSION`、`README.md` 版本徽章与页脚、`CHANGELOG.md` 版本小节；未创建 `Cargo.toml`、`src/`、`tests/`、`LICENSE`。
5. **提交**：两次提交，均不 push、均不含版本变更（M0 不升版）——`e70aedc docs: 新增任务清单与项目状态并完成首轮初始化`（本轮主交付，4 files +213/-5）与 `a0538a5 docs: 修正项目状态中报错原文的代码段标记`（本文件行内代码转义修正，1 行）。

---

## 3. 已知坑

1. **无 Rust 工程**：`Cargo.toml`、`Cargo.lock`、`src/`、`tests/`、`rust-toolchain.toml`、`.cargo/config.toml`、`deny.toml` 均不存在。`PROMPT.md` §7.2 的门禁命令一律记为「不可执行（无 `Cargo.toml`）」；本轮实测 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace` 报错原文均为 ``error: could not find `Cargo.toml` in `E:\Github\rust-uninstaller` or any parent directory``（退出码 1 / 101 / 101）。此类结果**既不记为通过，也不记为失败**。
2. **工具链版本冲突（D2，阻塞 T01/T07）**：文档要求 Rust **1.95**（`.github/CONTRIBUTING.md:60`、`docs/ARCHITECTURE.md:1361` 的 `channel = "1.95"`、`:1367` MSRV 依据、`:1383` `rust-version = "1.95"`），本机实测为 **1.99.0**；`rust-toolchain.toml` 尚未创建；`rustup toolchain list` 仅有 `stable-x86_64-pc-windows-msvc`（默认）与 `stable-x86_64-pc-windows-gnu`。
3. **门禁工具链缺失（D3，阻塞 T02/T07/T16）**：本轮实测 `cargo llvm-cov --version`、`cargo deny --version`、`cargo audit --version`、`cargo cyclonedx --version` 四条均返回 `error: no such command`（退出码 101）。`rustup component list --installed` 含 `llvm-tools-x86_64-pc-windows-msvc`、`clippy`、`rustfmt`、`rust-src`，即**缺的是 cargo 子命令而非 rustup 组件**。不可用时的降级顺序见 `docs/QA-PLAN.md:150` 与 `docs/ARCHITECTURE.md:1437`，任何降级必须书面回写文档，不得静默跳过。
4. **目标三元组只有 x86_64**：`rustup target list --installed` 仅含 `x86_64-pc-windows-msvc` 等主机目标，**没有 `i686-pc-windows-msvc`**；B2/B4 两个 i686 构建 job（`docs/QA-PLAN.md:157-159`）在安装该目标前无法执行。与 D2 一并裁定更省事。
5. **`LICENSE` 未发布（D4）**：`README.md:151-153`、`docs/ROADMAP.md:185` 说明许可证类型由权利人在引入源码前确定；`docs/ARCHITECTURE.md:1384` 的 `license = "LicenseRef-Proprietary"` 为临时口径。许可证发布前，仓库内容不得假定可自由再分发。
6. **文档基线数值漂移（用户裁定 D9：只记此处，不改 `PROMPT.md`）**：`PROMPT.md:46`「`docs/` 下 12 份文档」、`:147`「期望 12（当前基线）」、`:163` 的 V4「命中 4 处」与当前事实不符——初始化前 `docs/` 为 13 份（已含 `docs/PROJECT-KICKOFF.md`）、V4 为 8 处；初始化后 `docs/` 为 **15 份**（+`docs/TASKS.md`、`docs/STATE.md`）、V4 仍为 8 处（新增两份文件未产生命中）。`PROMPT.md:11` 的关联文档表未列 `docs/PROJECT-KICKOFF.md`。另 `docs/PROJECT-KICKOFF.md:296` 写「12 份 `docs/*.md`」、`:415` 写「当前 15 份 Markdown = `docs/` 下 12 份 + `README.md` + `CHANGELOG.md` + `.github/CONTRIBUTING.md`，本规格书为第 16 份」，与实测（`docs/` 初始化前 13 份、初始化后 15 份；全仓库 Markdown 按 `git ls-tree -r --name-only 7941b5f | grep -c '\.md$'` = **17**、`git ls-files | grep -c '\.md$'`（HEAD）= **19**，两份新增为 `docs/TASKS.md` 与 `docs/STATE.md`）不一致。**V3 判据当前以 `README.md` 文档索引一致（15 份）为准**；上述数字是否修订由主理人裁定。
7. **`PROMPT.md` 未进 `README.md` 文档索引与仓库结构树（D10 未决）**：`PROMPT.md` 已在仓库根且已入库，但 `README.md` 的文档索引与「仓库结构」代码块均未列它；本轮按 D9 的同类口径未改动，待 D10 裁决。另 `docs/` 新增 `TASKS.md`/`STATE.md` 后，`README.md`「文档索引」已补行，但 `PROMPT.md` 引用 TASKS/STATE 的初始化规则本身未受影响。
8. **门禁编号悬空（B-08/E-13，T04）**：`docs/QA-PLAN.md` 第 48、89、91、93 行 4 处引用 `GATE-09`，但 §3.2（`:141-148`）只定义 `GATE-01~GATE-08`；同文件 `:47-54` 的 QG-01~QG-08「门禁位置」列与门禁语义错配（如性能 QG-01 指向 GATE-07 已知漏洞）。该错配在 CI 搭建前必须闭环。
9. **外部环境未验证（D11）**：ENV-01~ENV-16 快照 VM、性能基准机（Win10 x64/SSD/16GB）、Win7 SP1 实机与 RDP 会话、MSVC 生成工具与 Windows SDK 的可用性均未在本机逐项验证。缺测试机属 `PROMPT.md` §8 的停止条件——T15/T16 开工前需主理人确认环境。
10. **占位符巡查的判据是人工的**：V4 的正则会把规则条文中的字面提及一起扫出（基线 8 处），新增命中必须逐条人工判定；因此不得为了让 V4 归零而改写 `CONTRIBUTING`/`ROADMAP`/`PROJECT-KICKOFF` 的规则原文。

---

## 4. 下一步

- **下一轮第一件事**：按 `docs/TASKS.md` §4 取第一条未完成且未被阻塞的任务 = **T04（QA 门禁编号对齐，B-08/E-13）**；T01/T02/T03/T05 受阻待用户裁决（D2~D5），T06 可执行但顺位在 T04 之后。
- **需主理人推进的裁决**：D2 工具链版本（含 i686 目标缺失）、D3 门禁工具策略、D4 `LICENSE`、D5~D8 需求裁决、D10 `PROMPT.md` 是否入索引、D11 测试环境、D12 M1 是否含 `installer.iss`。裁决闭环后按 TASKS.md 顺序解阻 T01/T02/T03/T05。
- **下一轮验收**：跑 `PROMPT.md` §7.1 的 V1~V5（V3 期望值改按 15 份核对，理由见已知坑 6），贴真实输出；§7.2 的命令继续记为「不可执行（无 `Cargo.toml`）」。

---

## 5. 本轮改动文件

| 文件 | 动作 |
| --- | --- |
| `docs/TASKS.md` | 新增 |
| `docs/STATE.md` | 新增（本文件） |
| `README.md` | 文档索引与仓库结构同步（`docs/` 13 → 15 份，补「执行约定」状态口径） |
| `CHANGELOG.md` | `[Unreleased]` 「文档」类目补记（不新增版本小节） |

> `PROMPT.md`、`docs/PROJECT-KICKOFF.md`、`VERSION`、`README.md` 的版本徽章与页脚、`CHANGELOG.md` 版本小节均**未改动**（M0 不逐次升 patch，`.github/CONTRIBUTING.md:205`）。
