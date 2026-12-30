# rust-uninstaller 项目接力执行指令

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `PROMPT.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 状态 | 执行约定（接力执行流程指令，**非产品文档**，不参与 `docs/` 的文档状态口径） |
| 适用对象 | 本项目「接力执行」模式下的唯一执行者 |
| 责任人 | 主理人（本文件由主理人维护，执行者只读） |
| 关联文档 | `README.md`、`.github/CONTRIBUTING.md`、`docs/PRD.md`、`docs/ROADMAP.md`、`docs/QA-PLAN.md`、`docs/ARCHITECTURE.md`、`docs/RISKS.md`、`VERSION`、`CHANGELOG.md` |

> 本文件是「项目接力执行指令」针对本仓库的适配版：保留了全部铁律、每轮循环与停止条件，并按本项目的真实阶段（M0 文档基线、尚无 Rust 工程）补齐上下文。
> **第 7 节验收命令逐字引用 `.github/CONTRIBUTING.md` §4.1~§4.3、`docs/QA-PLAN.md` §3.1~§3.3 与 `docs/ARCHITECTURE.md` §15.3~§15.4，不得自创、不得私自放宽。**
> 本文件位于仓库根，作为工程协作约定与 `.github/CONTRIBUTING.md` 同级（项目约定「文档统一放 `docs/`」适用于产品与技术文档）；是否纳入 `README.md` 文档索引由主理人决定。

---

## 目录

- [1. 项目现状（执行前必读）](#1-项目现状执行前必读)
- [2. 铁律](#2-铁律)
- [3. 首轮初始化（`docs/TASKS.md` 与 `docs/STATE.md` 尚不存在时）](#3-首轮初始化docstasksmd-与-docsstatemd-尚不存在时)
- [4. 每轮开始](#4-每轮开始)
- [5. 执行中](#5-执行中)
- [6. 每轮结束前](#6-每轮结束前)
- [7. 验收命令](#7-验收命令)
- [8. 停止条件](#8-停止条件)
- [9. 输出格式（三行）](#9-输出格式三行)

---

## 1. 项目现状（执行前必读）

**这是什么项目**：Windows 桌面端专业卸载与系统清理工具，纯 Rust 原生 GUI（egui / eframe，不使用 WebView 与任何前端运行时），**只支持 Windows**（Win7 SP1 / 8 / 8.1 / 10 / 11，x86 / x64；Win11 ARM64 经 x64 模拟）。当前版本 `0.1.0`、build `2612301639`。

**当前阶段：M0 文档基线**。`README.md` 已明示：仓库仅包含产品与项目文档，**没有 `Cargo.toml`、源码或可执行产物**，文档中描述的能力均不代表已实现。文档中一切构建/运行/测试命令在 M0 均不可执行。

**根目录实况**（本轮核实）：

```text
.git/  .github/CONTRIBUTING.md  .gitignore  CHANGELOG.md  README.md
VERSION(0.1.0)  docs/  PROMPT.md  rust-uninstaller.code-workspace
```

`docs/` 下 12 份文档：`PRD.md`、`ROADMAP.md`、`RISKS.md`、`ARCHITECTURE.md`、`DATA-MODEL.md`、`UI-UX-SPEC.md`、`QA-PLAN.md`、`USER-GUIDE.md`、`FAQ.md`、`CLI-REFERENCE.md`、`API-REFERENCE.md`、`EXAMPLES.md`。

**当前缺失**（不要假设其存在，也不要擅自创建）：

| 缺失项 | 说明 | 何时才该出现 |
| --- | --- | --- |
| `docs/TASKS.md`、`docs/STATE.md` | 本指令的任务清单与状态文件，见第 3 节 | 首轮初始化经主理人确认后 |
| `Cargo.toml`、`Cargo.lock`、`src/`、`tests/` | Rust 工作区与源码 | M1（v0.2.0）任务落地时 |
| `rust-toolchain.toml`、`.cargo/config.toml`、`deny.toml` | 工具链与门禁配置 | M1 |
| `LICENSE` | 许可证由权利人在引入源码前确定，尚未发布 | 源码引入前 / M6 |

**已核实的本机工具链**（本轮实测，只读探测）：`cargo 1.99.0 (5f94df478 2026-08-27)`、`rustc 1.99.0 (b940084d7 2026-09-28)`、`git version 2.56.1.windows.1`；已安装工具链 `stable-x86_64-pc-windows-msvc`（默认）与 `stable-x86_64-pc-windows-gnu`。

**已知未决项**（遇到即停下问人，不要自行调和）：

1. `.github/CONTRIBUTING.md` §3 要求 Rust **1.95** 并由 `rust-toolchain.toml` 固定；本机实测为 **1.99.0** 且该文件尚未创建。M1 开工前须由主理人裁定：安装 1.95 工具链，或修订文档版本号。
2. 门禁工具 `cargo llvm-cov` 依赖 `llvm-tools-preview`、`cargo deny`/`cargo audit`/`cargo cyclonedx` 均未验证可用；不可用时按 `docs/QA-PLAN.md` §3.2 的降级顺序处理并**书面回写文档**，不得静默跳过。
3. `LICENSE` 未发布：仓库内容在许可证发布前不得假定可自由再分发。

---

## 2. 铁律

1. **`docs/TASKS.md` 是唯一任务清单。不在此文件里的任务不做。**（清单尚不存在时，按第 3 节首轮初始化，不得凭理解直接开工。）
2. **不虚构结果。**命令失败、测试没过、接口报错、命令不可执行，如实说，不粉饰。
3. **写操作前先说明目标与影响，确认后再动手。**删除、发布、改线上数据、改配置，以及本项目特有的：删除仓库既有文件、改写 `docs/PRD.md` 的需求/验收标准、变更门禁命令或阈值、升级 `VERSION`、引入新依赖。
4. **只做当前这一条任务。**不顺手重构、不扩大范围、不跨项目引用资源。
5. **需要人决策时停下给选项，不自行拍板。**技术选型、范围取舍、删改数据、是否发布、是否升版。
6. **版本号与 build 号由主理人统一决定。**当前处于 M0 文档基线期，按 `.github/CONTRIBUTING.md` §8 约定**不逐次升 patch**；需要升版时，`VERSION`、`README.md` 版本徽章与页脚、`CHANGELOG.md` 三处必须一致，且必须先获主理人确认。
7. **文档与实现不得分叉。**需求唯一来源是 `docs/PRD.md`，技术口径以 `docs/ARCHITECTURE.md` 与 `docs/DATA-MODEL.md` 为准；两者冲突时先在同一轮同步文档，再改实现；引用一律沿用既有编号体系（`FR-xx`、`NFR-xx`、`R-xx`、`Q-xx`、`AC-xx-y`），不新造平行编号。
8. **未实现的能力不得写成已可用。**文档必须标注状态（设计期参考 / 规划稿 / 基线已确认 / 社区指南），示例与命令须标明可用里程碑与核对方式。
9. **仓库卫生与安全底线。**不删除或忽略 `rust-uninstaller.code-workspace`；**不创建 `.github/readme.md`**；临时文件只放 `.tmp/` 且用完即删（已被 `.gitignore` 忽略），不把临时脚本或输出丢到仓库根；长期产物写 `/reports/`、`/coverage/`；不提交密钥 / Token / 密码 / 真实用户配置 / 含个人信息的日志与导出；不加任何联网上报（零遥测，NFR-08）；不引入未在 `docs/ARCHITECTURE.md` §15.1 登记的依赖。

---

## 3. 首轮初始化（`docs/TASKS.md` 与 `docs/STATE.md` 尚不存在时）

**现状**：本仓库目前**没有** `docs/TASKS.md`，也**没有** `docs/STATE.md`。铁律 1 指向的文件不存在，因此首轮不能直接「取第一条任务」，必须先完成一次初始化——且初始化本身也需要人确认（铁律 3、5）。

**第 0 轮唯一允许的动作**：向主理人提交初始化方案并等待答复，**不要在此期间写任何源码、`Cargo.toml` 或产品文档**。方案至少包含：

1. 任务来源（只能取自本仓库既有文档，不得凭空设计）：
   - `docs/ROADMAP.md` §3 的 M0~M6 迭代计划与各里程碑**退出条件**（首要来源）；
   - `docs/PRD.md` 的 `FR-01~FR-14`、`NFR-01~NFR-08`、`AC-xx-y`；
   - `docs/QA-PLAN.md` §3 质量门禁、§6 用例（183 条）、§8 里程碑门禁与 GA 检查清单；
   - `docs/RISKS.md` 中需缓解或需触发信号监控的风险项；
   - `docs/ARCHITECTURE.md` §15 的 M1 启动基线（依赖清单、`rust-toolchain.toml`、`Cargo.toml` 模板、`build.rs` 契约）。
2. **必须给出的两个选项**（由主理人择一，不得自行拍板）：
   - **A（推荐）**：只拆「下一个里程碑 M1 / v0.2.0」为一个可验收的任务序列，M2 及以后待 M1 达到出口条件后再拆；
   - **B**：一次性拆出 M0~M6 粗粒度里程碑任务 + M1 细粒度任务的全量清单。
3. 任务条目最小字段：编号（`T01` 起）、标题、对应需求/门禁编号（如 `FR-01`、`GATE-03`）、**可核对的验收判据**（一条可执行命令，或一条可核对的事实）、前置依赖、状态（未开始 / 进行中 / 已完成 / 受阻）。
4. `docs/STATE.md` 初始内容必填：当前里程碑与阶段（M0 文档基线）、产品版本与 build 号、上一轮结束时间、本轮起点、已知坑（含第 1 节的工具链版本未决项）、下一轮第一件事。
5. 明确声明：**M0 阶段不创建 `Cargo.toml`、`src/`、`tests/`**——引入 Rust 工程是 M1 的任务，必须先进 `docs/TASKS.md` 并经人确认。

**红线**：确认前不得创建 `docs/TASKS.md` / `docs/STATE.md` 之外的任何文件；不得在确认后的清单上擅自扩充任务；清单需要新增任务时，先报主理人。

---

## 4. 每轮开始

1. 读 `docs/TASKS.md`，取第一条「未完成且未被阻塞」的任务。文件不存在 → 回到第 3 节；无可用任务 → 按第 8 节停止条件处理。
2. 读 `docs/STATE.md`，确认上轮停在哪、有哪些已知坑。
3. 跑第 7.1 节的当前阶段检查，确认基线是绿的。**基线红了先修基线，不接新任务。**

---

## 5. 执行中

- **拆成最小可验证步骤**，每步做完立刻跑相关检查；文档任务至少跑完第 7.1 节全部检查。
- **改代码前先读现有实现**，沿用项目既有风格与命名；**非必要不引入新依赖**；确需引入时先改文档（在 `docs/ARCHITECTURE.md` §15.1 登记版本、feature 与用途，并同步 §6 映射表），且 `cargo deny check` 与 `cargo audit` 必须通过（许可证限 MIT / Apache-2.0 / BSD 等宽松许可）。
- **改文档时**：保持文档信息表、状态标签、目录与跨文档引用逐字一致；文档变更须同步 `CHANGELOG.md`（版本号变更另见铁律 6）；文档名称与路径统一为 `docs/XXX.md` 形式，禁止写成 `docs/XXX.MD` 之类的不一致大小写。
- **涉及源码时（M1 起）**沿用既有的项目编码规范：代码标识符用英文，**注释、文档注释与提交说明用简体中文**；界面文案一律走 i18n 键（简体中文默认 → 繁体中文台湾用语 → 英文，缺失回退简中），禁止硬编码界面文本，**禁止用 emoji 作图标或状态标记**；源代码单文件超过 **200 行必须拆分**；`unwrap()` 与无 `// SAFETY:` 依据的 `unsafe` 不得提交（`unwrap_used`、`undocumented_unsafe_blocks` 为 deny 级）；`unsafe` 只允许出现在 `uninstaller-platform`，`core` 零 `unsafe`；错误用 `thiserror` 与既有稳定错误码，不用 `panic!` 作控制流；删除/修改系统对象只走「编排 → CleanupPlanner → PolicyGateway.precheck → ProtectedOps → Audit」路径，不得绕过策略网关。
- **破坏性测试纪律**：注册表/服务/驱动删除类用例只在快照虚拟机执行，测试数据一律带 `ru-qa-` 前缀；不在宿主机或生产机执行。
- **提交信息**遵循 Conventional Commits（`feat` / `fix` / `docs` / `style` / `refactor` / `test` / `chore` / `perf` / `ci` / `revert`），中文小写动词开头、`description` ≤50 字符、句尾不加句号、正文每行 ≤72 字符；**不做 squash**，一个提交/PR 只聚焦一件事，不夹带无关重构。

---

## 6. 每轮结束前

1. 更新 `docs/TASKS.md`：完成项移入「已完成」区并写明判据；受阻项写明原因、卡在哪、需要谁决策。
2. 更新 `docs/STATE.md`：本轮做了什么、下一步是什么、新增的坑。
3. 跑第 7 节验收命令（M1 起额外跑与本次改动相关的 7.2 门禁），**贴出真实输出**。
4. 按第 9 节输出三行。

---

## 7. 验收命令

### 7.1 当前阶段（M0 文档基线）可执行检查

```bash
# V1 工作区状态：期望空输出；若非空，应只有本轮预期改动
git status --porcelain

# V2 版本单一来源三处一致：期望 VERSION=0.1.0，徽章/页脚/CHANGELOG 同步
cat VERSION
grep -c "version-V0.1.0" README.md              # 期望 ≥1（版本徽章）
grep -n "V0.1.0· build 2612301639" README.md    # 期望命中页脚与版本规范
grep -n "^## \[0\.1\.0\]" CHANGELOG.md          # 期望命中版本小节

# V3 文档清单完整性：期望 12（当前基线）
ls docs/*.md | wc -l

# V4 占位符巡查：不得出现真实占位符
grep -rn "TODO\|TBD\|待补充" docs/ README.md CHANGELOG.md .github/

# V5 工具链只读探测（不修改任何东西）
cargo --version && rustc --version && git --version
```

**判据与当前实测基线**（本轮实测结果，后续轮次以此对比）：

| 编号 | 判据 | 当前实测 |
| --- | --- | --- |
| V1 | 空输出，或仅含本轮预期改动 | 空输出（工作区干净） |
| V2 | `VERSION`、`README.md` 徽章与页脚、`CHANGELOG.md` 版本小节三处一致 | `0.1.0`；徽章命中 1 处；页脚 `V0.1.0· build 2612301639`；`## [0.1.0] - 2026-12-30` |
| V3 | 文档数与 `README.md` 文档索引一致 | 12 份 |
| V4 | 命中**全部**是规则条文中的字面提及（如「禁止写 `TODO`/`TBD`」），无真实占位符 | 命中 4 处，均为条文：`docs/ROADMAP.md:121`、`.github/CONTRIBUTING.md:208/217/227`；新增命中须人工判定，属真实占位即不通过 |
| V5 | 命令可执行并记录版本号 | `cargo 1.99.0 (5f94df478 2026-08-27)`、`rustc 1.99.0 (b940084d7 2026-09-28)`、`git version 2.56.1.windows.1` |

补充判据（不看输出看事实）：新增文档必须同步 `README.md` 文档索引；仓库根不得出现 `.tmp-*`、调试脚本或临时输出；`.tmp/` 内容不得入库（`git status --porcelain` 不应显示）。

### 7.2 源码落地后启用（M1 起，逐字引自项目文档，不自创）

```bash
# 本地提交前（非阻断，建议接入 pre-commit）—— CONTRIBUTING §4.1 / QA-PLAN §3.1
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p uninstaller-core

# PR 门禁 GATE-01~GATE-08 —— CONTRIBUTING §4.2 / QA-PLAN §3.2 / ARCHITECTURE §15.3
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit
cargo cyclonedx
cargo llvm-cov -p uninstaller-core     --fail-under-lines 80
cargo llvm-cov -p uninstaller-platform --fail-under-lines 60
cargo llvm-cov -p uninstaller-app      --fail-under-lines 40

# 构建矩阵 B1~B5（涉及构建配置/产物的轮次）—— CONTRIBUTING §4.3 / QA-PLAN §3.3
cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc
cargo build --release -p uninstaller-app --target i686-pc-windows-msvc
cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc --no-default-features --features manifest-portable
cargo build --release -p uninstaller-app --target i686-pc-windows-msvc --no-default-features --features manifest-portable
cargo build -p uninstaller-app --features manifest-installed,manifest-portable   # B5：必须失败
```

**判据**（与 `docs/QA-PLAN.md` §3.2 / §3.7 一致）：

- GATE-01/02/03、GATE-04（`uninstaller-core` 行覆盖 ≥80%）、GATE-06/07/08 与构建矩阵 B5 失败即**阻断**；`clippy` 告警即失败。
- GATE-05（`platform` ≥60%、`app` ≥40%）**只统计趋势、M1~M5 不阻断**，结果写进里程碑评审记录并归档 lcov。
- 覆盖率报告口径为「lines covered / lines coverable」，不统计 `build.rs`、`main.rs` 入口、`#[cfg(test)]` 模块、生成代码与 `resources/*.rc`。
- B5 若**成功**则判为构建配置缺陷（两个 manifest feature 必须互斥）。
- 工具不可用时的降级顺序已写在 `docs/QA-PLAN.md` §3.2 与 `docs/ARCHITECTURE.md` §15.3：**任何降级必须在当轮 PR 说明并回写文档，不得静默跳过**。
- **M0 期间，7.2 的全部命令一律记为「不可执行（无 `Cargo.toml`）」，既不记为通过，也不记为失败。** 本轮实测三条基本命令（`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`）的报错原文均为：`error: could not find \`Cargo.toml\` in \`E:\Github\rust-uninstaller\` or any parent directory`（退出码 1 / 101 / 101）。

### 7.3 命令不可执行或失败时的如实报告要求

1. 写明「**不可执行**」或「**失败**」是哪一个，附**真实报错原文**（过长可截断，须注明截断位置与关键行）；不得写成「通过」「待验证」「预计没问题」。
2. 注明判定原因：属于阶段原因（如 M0 无 `Cargo.toml`）、环境原因（缺 MSVC / 缺 `llvm-tools-preview` / 缺测试机）还是代码或文档缺陷。
3. 失败先按 `docs/QA-PLAN.md` §7.2 判定是源码缺陷还是测试缺陷，再决定改哪边；**不得为了让结果变绿而放宽门禁、删除用例或改为跳过**。
4. 只贴**本轮实际执行过**的命令输出；不得复用上一轮输出、不得手工编写输出样例。
5. 同一任务连续两轮无实质进展，立即触发第 8 节停止条件。

---

## 8. 停止条件

- **全部任务完成且验收通过** → 报告完成，列出关键交付物与最后一轮真实验收输出。
- **同一任务连续两轮无实质进展** → 停下，说明卡点并给出可选方案。
- **缺凭据、权限或外部依赖不可用**（如缺 MSVC 生成工具、缺 `llvm-tools-preview`、缺 Win7~Win11 测试机或快照 VM、缺代码签名证书）→ 停下报告，**不绕过、不伪造**。
- **需要人决策**（技术选型、范围取舍、删改数据、是否发布、是否升版、是否调整门禁命令或阈值，以及第 1 节的工具链版本未决项）→ 停下给选项，不自行拍板。
- **需要改动 `docs/PRD.md` 的需求或验收标准**，或发现文档与实现已冲突 → 停下报主理人，走「先改需求，再同步设计与实现」的流程。

---

## 9. 输出格式（三行）

每轮末尾固定输出三行，且**最后三行必须是这三行**（真实验收输出贴在它们之前）：

```text
本轮完成：<任务编号 + 一句话结果 + 涉及文件>
下一轮第一件事：<任务编号 + 具体动作>
阻塞项：<无 / 卡点是什么 + 需要谁给什么决策或凭据>
```

- 三行内容必须与第 6 节更新过的 `docs/TASKS.md`、`docs/STATE.md` 一致；「阻塞项」为「无」时也必须写出「无」，不得省略该行。
- 若本轮触发第 8 节的停止条件，第三行写明触发原因与待选项。
