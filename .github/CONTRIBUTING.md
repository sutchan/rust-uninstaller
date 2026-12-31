# 贡献指南（CONTRIBUTING）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `.github/CONTRIBUTING.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档版本 | v0.1.0（修订 2） |
| 文档状态 | 社区指南（M1 首批落码进行中）：**Rust 三 crate 工作区与 `crates/uninstaller-core` 首批源码已落盘（含 61 个单元测试），尚无 `rust-uninstaller.exe` 可执行产物**（B1~B4 链接受缺 Windows SDK 阻塞，`docs/STATE.md` §3 第 1 条）；构建与门禁命令按 §4「当前状态」执行，阈值与命令来自 `docs/ARCHITECTURE.md` §15 与 `docs/QA-PLAN.md` §3 |
| 适用对象 | 代码贡献者、文档贡献者、评审者、发布负责人 |
| 关联文档 | `README.md`、`docs/PRD.md`、`docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/QA-PLAN.md`、`docs/RISKS.md`、`docs/USER-GUIDE.md`、`docs/EXAMPLES.md` |

---

## 目录

- [1. 欢迎与适用范围](#1-欢迎与适用范围)
- [2. 先读哪些文档](#2-先读哪些文档)
- [3. 开发环境准备](#3-开发环境准备)
- [4. 构建与质量门禁](#4-构建与质量门禁)
- [5. 目录与 crate 结构](#5-目录与-crate-结构)
- [6. 编码规范](#6-编码规范)
- [7. 测试要求](#7-测试要求)
- [8. 提交规范](#8-提交规范)
- [9. PR 流程](#9-pr-流程)
- [10. 文档贡献规范](#10-文档贡献规范)
- [11. Issue 规范](#11-issue-规范)
- [12. 合规与许可](#12-合规与许可)

---

## 1. 欢迎与适用范围

rust-uninstaller 是 Windows 桌面端专业卸载与系统清理工具，**纯 Rust + 原生 GUI（egui/eframe）**，不使用 WebView 或任何前端运行时，**只支持 Windows**（Win7 SP1 / 8 / 8.1 / 10 / 11；x86 / x64；Win11 ARM64 通过 x64 模拟运行），不提供 macOS / Linux 实现。

本项目是 **clean-room 独立实现**：仅在功能分类与交互模式上参考公开的第三方卸载工具（CrystalIDEA Uninstall Tool v3.8.2）设计，**不复用**其代码、图标、界面美术、文案、私有文件格式、配置文件、激活机制或内核驱动二进制，也不声称与其存在任何关联、合作或授权关系（`docs/PRD.md` §1.4；`docs/ARCHITECTURE.md` ADR-007）。

**当前阶段**：M1 工程落地（`v0.2.0`，未发布）。仓库已有三 crate 工作区与 core 规则基座（T07/T08 代码完成，`docs/TASKS.md` §3、§5），但**尚无任何可执行产物**（B1~B4 待 Windows SDK），任何「功能可用」的描述仍不成立；贡献前请先读下一节。

## 2. 先读哪些文档

| 角色 | 必读 | 按需查阅 |
| --- | --- | --- |
| 所有贡献者 | `README.md`、`docs/PRD.md`（唯一需求来源）、`docs/ARCHITECTURE.md` §15（M1 启动基线） | `docs/RISKS.md`、`docs/ROADMAP.md` |
| 实现者（core） | `docs/DATA-MODEL.md`（类型、DDL、导出 schema）、`docs/ARCHITECTURE.md` §8（策略网关）、§9（子系统） | `docs/QA-PLAN.md` §6（用例） |
| 实现者（platform） | `docs/ARCHITECTURE.md` §6（Windows API 映射）、§15.1（依赖与 feature 全集）、§15.5（能力探测清单） | `docs/RISKS.md` R-06、R-13 |
| 实现者（app / UI） | `docs/UI-UX-SPEC.md`（布局、对话框、快捷键、语义 id、i18n）、`docs/ARCHITECTURE.md` §15.6（i18n 键规则） | `docs/EXAMPLES.md` §1、§6 |
| 文档 / 产品 | `docs/PRD.md`、`docs/ROADMAP.md`、`docs/RISKS.md`、`docs/UI-UX-SPEC.md` | `docs/USER-GUIDE.md`、`docs/FAQ.md` |
| QA / 测试 | `docs/QA-PLAN.md`（全量）、`docs/DATA-MODEL.md` §8（夹具来源） | `docs/EXAMPLES.md` §5 |

**文档优先原则**：需求以 `docs/PRD.md` 为准，技术实现细节以 `docs/ARCHITECTURE.md` 与 `docs/DATA-MODEL.md` 为准；两者不一致时先在同一轮同步修正文档，再改代码，不得让文档与实现分叉（`docs/PRD.md` §8 冲突处理约定）。

## 3. 开发环境准备

工具链与目标平台由仓库文件写死，**与 `docs/ARCHITECTURE.md` §15.1/§15.2 一致**：

| 项 | 要求 | 依据 |
| --- | --- | --- |
| Rust 版本 | **1.99**（用户裁决 **D2**；由 `rust-toolchain.toml` 的 `channel = "1.99"` 固定，`Cargo.toml` 写 `rust-version = "1.99"`） | `docs/ARCHITECTURE.md` §15.2 |
| 组件 | `rustfmt`、`clippy`、`rust-src` | 同上 |
| 目标三元组 | `x86_64-pc-windows-msvc`、`i686-pc-windows-msvc` | 同上 |
| C 链接器 | MSVC 生成工具（Visual Studio Build Tools）+ Windows SDK | 同上；`README.md`「构建与运行前置条件」 |
| 依赖获取 | 只使用 crates.io 上 `docs/ARCHITECTURE.md` §15.1 列表中的 crate；**禁止运行时下载执行代码**；提交时 `Cargo.lock` 一并入库 | §15.1；`docs/PRD.md` NFR-08 |

约定：

- 不要再在本地或 CI 里 `rustup update`；工具链由 `rust-toolchain.toml` 保证一致。
- CRT 静态链接通过 `.cargo/config.toml` 的 `rustflags = ["-C", "target-feature=+crt-static"]` 固定（不要用 `RUSTFLAGS` 环境变量，见 §15.3）。
- 新增依赖前先改文档：在 `docs/ARCHITECTURE.md` §15.1 登记版本、feature 与用途，并同步 `docs/ARCHITECTURE.md` §6 映射表；`cargo deny check` 与 `cargo audit` 必须通过（许可证限 MIT / Apache-2.0 / BSD 等宽松许可，见 ADR-007）。

## 4. 构建与质量门禁

**当前状态**：Rust 三 crate 工作区已落盘（根 `Cargo.toml`/`Cargo.lock` 与 `crates/`），以下命令可在仓库直接执行；本机缺 Windows SDK 时 `cargo test --workspace` 与需链接的构建不可执行，暂以 `cargo test -p uninstaller-core` 与 `cargo check --workspace --all-targets` 验证（`docs/STATE.md` §3 第 1 条）。命令与阈值**逐字引用** `docs/ARCHITECTURE.md` §15.3/§15.4 与 `docs/QA-PLAN.md` §3.2/§3.3，不得自创或私自放宽。

### 4.1 本地提交前（`docs/QA-PLAN.md` §3.1，非阻断，建议接入 pre-commit）

```text
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p uninstaller-core
```

### 4.2 PR 门禁（`docs/QA-PLAN.md` §3.2 GATE-01~GATE-08；`docs/ARCHITECTURE.md` §15.3）

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
cargo audit
cargo cyclonedx
cargo llvm-cov -p uninstaller-core     --fail-under-lines 80
cargo llvm-cov -p uninstaller-platform --fail-under-lines 60
cargo llvm-cov -p uninstaller-app      --fail-under-lines 40
```

| 门禁 | 成功判据 | 是否阻断 |
| --- | --- | --- |
| GATE-01 格式 / GATE-02 静态检查 / GATE-03 测试 | 退出码 0；`clippy` 告警即失败（`unwrap_used`、`undocumented_unsafe_blocks` 为 deny 级）；测试全绿 | 是 |
| GATE-04 覆盖率（`uninstaller-core` 行覆盖 ≥80%） | 不低于门槛且不低于上一里程碑 | **是**（唯一阻断的覆盖率门禁） |
| GATE-05 覆盖率（`uninstaller-platform` ≥60% / `uninstaller-app` ≥40%） | 只输出趋势报告（CI 中 `continue-on-error: true` 并归档 lcov） | 否（M1~M5）；M6 由主理人按趋势决定是否升级 platform |
| GATE-06 `cargo deny check` / GATE-07 `cargo audit` / GATE-08 SBOM | 无被拒许可证、无未被批准的高危公告、归档齐全且版本与 `VERSION` 一致 | 是 |

补充口径（`docs/QA-PLAN.md` §3.7、`docs/ARCHITECTURE.md` §15.3）：

- 覆盖率分母固定为「lines covered / lines coverable」；不统计 `build.rs`、`main.rs` 入口、`#[cfg(test)]` 模块、生成代码与 `resources/*.rc`。
- 规则类用例即使所在 crate 覆盖率超线也不得缺失：`docs/DATA-MODEL.md` §3.1、§3.2、§3.3、§3.4、§4.4、§6.1 与 `docs/ARCHITECTURE.md` §15.4、§15.6。
- `#[ignore]` 与 `#[cfg(not(windows))]` 排除的代码行数超过该 crate 总行数 **15%** 时，须架构师书面确认，否则不得合并。
- `egui_kittest` 为 `uninstaller-app` 的 **dev-dependency**，M1~M2 在 CI 中非阻断，M3 里程碑评审决定是否升级为阻断；**不得进入发布产物**、不得引入 `wgpu`（`docs/QA-PLAN.md` §3.6）。

### 4.3 构建与产物（`docs/ARCHITECTURE.md` §15.4；`docs/QA-PLAN.md` §3.3）

```text
# 安装模式（默认 feature = manifest-installed）
cargo build --release -p uninstaller-app
cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc
cargo build --release -p uninstaller-app --target i686-pc-windows-msvc

# 便携模式（manifest-portable）
cargo build --release -p uninstaller-app --no-default-features --features manifest-portable
cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc --no-default-features --features manifest-portable
cargo build --release -p uninstaller-app --target i686-pc-windows-msvc --no-default-features --features manifest-portable

# 反向用例 B5：两个 manifest feature 同时开启必须失败
cargo build -p uninstaller-app --features manifest-installed,manifest-portable
```

- 矩阵：`{i686, x86_64} × {manifest-installed, manifest-portable}` 共 4 个 job，各产出 exe + sha256 并归档 `Cargo.lock` 与 SBOM。
- 产物命名：安装模式 `rust-uninstaller.exe`、便携模式 `rust-uninstaller-portable.exe`；便携包内含 `portable.flag`。
- `version` 单一来源是仓库根 `VERSION`；`build.rs` 会比对 `VERSION` 与 `[workspace.package].version`，不一致即中止构建（§15.3）。
- `build.rs` **禁止**任何网络访问或执行外部程序（§15.4；`docs/PRD.md` NFR-08）。
- `eframe` 必须 `default-features = false` 并启用 `glow`（**不得启用默认 `wgpu`**）：Win7 没有 DX12/Vulkan 后端（§15.1；ADR-001 修订；`docs/RISKS.md` R-13）。

## 5. 目录与 crate 结构

工作区成员与边界（`docs/ARCHITECTURE.md` §4.1、§15.3）：

| 成员 | 定位 | 是否允许调用 Win32 | 交付阶段 |
| --- | --- | --- | --- |
| `crates/uninstaller-core` | 纯逻辑：类型、搜索、策略、计划、状态机、导出、i18n、配置模型、日志抽象 | **否**（可用 `#[cfg(test)]` 假实现跑在非 Windows runner） | M1 起 |
| `crates/uninstaller-platform` | `PlatformProvider` 的 Windows 实现、受保护操作执行端 | **是（唯一允许处）** | M1 起 |
| `crates/uninstaller-app` | 二进制 `rust-uninstaller`：egui/eframe UI、CLI、单实例、托盘、任务调度桥 | 仅经 platform 间接使用 | M1 起 |
| `crates/uninstaller-driver` | 条件性 minifilter 驱动（P3） | 是（内核态） | P3，条件触发；已在 `[workspace] exclude`，不进默认构建 |

- 文件清单（M1 起的实施蓝图）见 `docs/ARCHITECTURE.md` §4.2，§15.7 补齐了 `crates/uninstaller-platform/src/win/consts.rs` 与 `crates/uninstaller-app/src/ui/ids.rs`。
- **任何单文件不得同时包含「Win32 调用」与「业务规则判定」**（`docs/ARCHITECTURE.md` §4.3），以保证 `core` 可脱离 Windows 单测。
- 文档统一放 `docs/`；仓库根只保留构建工具/平台约定文件与社区惯例文档（`README*`、`CHANGELOG.md`、`VERSION`、`.gitignore`、`Cargo.toml` 等）；社区健康文件统一放 `.github/`（**不要创建 `.github/readme.md`**）；长期产物写约定目录（`/reports/`、`/coverage/` 等，均已在 `.gitignore` 中忽略）；会话级临时文件只放 `.tmp/` 且不入库。

## 6. 编码规范

| 项 | 规范 |
| --- | --- |
| 语言 | 代码标识符用英文；**注释、文档注释、提交说明用简体中文**（用户可见文案一律走 i18n 键，不写进代码） |
| 文件规模 | 源代码文件**单文件超过 200 行必须拆分**：按职责/关注点提取子模块（如独立的 `parts` / `utils` / `types` 文件），保持公开 API 稳定，无例外；`*_test.rs` 与被测文件同目录或独立 `tests/`（`docs/ARCHITECTURE.md` §4.3） |
| 命名 | 类型/枚举/特质 `PascalCase`；函数、变量、模块、文件名 `snake_case`；常量与静态量 `SCREAMING_SNAKE_CASE`；UI 语义 id 与 CSS 类 `kebab-case` |
| 关键逻辑 | 复杂逻辑必须有中文注释说明「为什么」；`unsafe` 块必须在 `// SAFETY:` 注释中写明依据（`undocumented_unsafe_blocks = "deny"`），并标注对应的文档化 API 名称 |
| `unsafe` 边界 | **只允许出现在 `uninstaller-platform`**；`core` 零 `unsafe`；`app` 仅在必要时经 platform 调用（`docs/ARCHITECTURE.md` §4.1、§15.1） |
| 错误处理 | 禁止 `unwrap()`（`unwrap_used = "deny"`）与 `panic!` 作为控制流；错误类型用 `thiserror`，错误码取 `docs/ARCHITECTURE.md` §15.6 的稳定字符串；日志与 UI 展示不含裸错误码而给「操作 + 对象 + 人话说明 + 建议」（§9.7） |
| 写路径 | 业务代码只经 `UI/编排 → CleanupPlanner → PolicyGateway.precheck → ProtectedOps → Audit` 删除/修改系统对象，**禁止绕过策略网关直接删注册表或文件**（§8） |
| 界面与图标 | **禁止用 emoji 作图标或状态标记**；图标一律内置单色矢量（`docs/UI-UX-SPEC.md` §7.4）；状态用文本 + 颜色 + 语义 id |
| 语义 id | 33 个 kebab-case id 集中在 `crates/uninstaller-app/src/ui/ids.rs` 登记，与 `docs/UI-UX-SPEC.md` §10 一一对应，同时作为 AccessKit 标识（§15.7） |
| i18n | 优先级 **简体中文（默认）→ 繁体中文（台湾用语）→ 英文**；三语词条必须齐全且同键；缺失键回退 `zh-CN` 并记 Debug；禁止硬编码界面文案；键只新增不改名，命名规则见 §15.6 |
| 日志与脱敏 | 命令行 `password`/`token`/`key`/`license` 等参数值替换为 `***`；路径中的用户名替换为 `%USER%`；注册表值数据不进日志正文；`uninstall_command` 永不进导出（`docs/DATA-MODEL.md` §4.4；§9.7） |
| 临时文件 | 只放项目根 `.tmp/`，用完即删，已被 `.gitignore` 忽略；不得把临时脚本/输出写到仓库根；需长期留存的证据并入 `docs/` 或测试断言 |
| 调试残留 | 禁止提交 `console`-风格打印调试（本项目以 `tracing` 记录日志）、注释掉的死代码或 `dbg!` |

## 7. 测试要求

依据 `docs/QA-PLAN.md`：

- **新增或修改的逻辑必须带单元测试**；`uninstaller-core` 不得依赖 Windows（用 `FakePlatformProvider` 与注入的时钟，可在 Linux runner 执行，`docs/ARCHITECTURE.md` §15.3）。
- **规则类用例不可缺失**：`docs/DATA-MODEL.md` §3.1（去重键/`AppId` 4 例基准）、§3.2（分组优先级）、§3.3（风险分级 6 条）、§3.4（默认勾选式）、§4.4（转义与脱敏）、§6.1（迁移存在性与幂等）与 `docs/ARCHITECTURE.md` §15.4（哈希规则）、§15.6（i18n 键规则）。
- **破坏性用例（注册表删除、服务/驱动删除、延迟删除）只在快照虚拟机执行**，禁止在宿主机或生产机执行；测试数据一律带 `ru-qa-` 前缀（`docs/QA-PLAN.md` §5.1、§2.4）。
- 合成安装包与黄金清单一次建立、全程复用；夹具存放位置按 `docs/QA-PLAN.md` §5.3 的规划路径（`tests/fixtures/`，M1 落地创建）；`tests/fixtures/json/` 的夹具与 `docs/DATA-MODEL.md` §8 示例逐字段一致。
- **测试不得写入真实用户配置**：跑会落盘的用例时使用隔离的数据根（临时目录副本），结束后清理；生成的报告与截图写入 `/reports/`（已被忽略）。
- UI 用例（`egui_kittest`）只允许三类查询型断言：语义 id 可达性、交互后状态变化、快捷键作用域焦点判定；**不做像素级 diff 阻断**（`docs/QA-PLAN.md` §3.6）。
- 用例编号与追踪矩阵见 `docs/QA-PLAN.md` §6 与 §9；新增用例须回填追踪矩阵。

## 8. 提交规范

采用 Conventional Commits 风格，与仓库 `git-workflow` 约定一致：

```text
<type>: <description>

[可选正文]

[可选页脚]
```

| type | 含义 |
| --- | --- |
| `feat` | 新增功能 |
| `fix` | 缺陷修复 |
| `docs` | 文档变更 |
| `style` | 代码风格调整（不影响行为） |
| `refactor` | 重构（不改外部行为） |
| `test` | 测试相关 |
| `chore` | 构建、依赖、配置变更 |
| `perf` | 性能优化 |
| `ci` | CI/CD 配置变更 |
| `revert` | 回滚 |

- `description` 用简体中文，**≤50 字符**，小写动词短语开头、句尾不加句号；正文每行 ≤72 字符。
- **版本号**：每次修改（含纯文档）至少升一个 **patch**（新功能升 minor、破坏性变更升 major），并同步 `VERSION`、`README.md` 的版本徽章与页脚、`CHANGELOG.md`；提交正文或页脚须注明新版本号（例：`docs: 同步示例与贡献指南并更新版本至 v0.1.1`）。当前基线版本为 `0.1.0`、build `2612301639`，由发布/主理人统一变更。**M0 文档基线期内，版本号与 build 号由主理人统一决定（当前 `0.1.0` / `2612301639`），不逐次升 patch；进入 M1 引入源码后按本节执行。**M1 首批落码轮（2026-12-31）仍保持 `0.1.0` / `V0.1.0· build 2612301639` 不升版**，待 T16「M1 出口门禁」通过时统一升 `0.2.0`，并同步 `VERSION`、`README.md` 徽章与页脚、`CHANGELOG.md` 版本小节、各文档信息表与 `Cargo.toml` 的 `[workspace.package].version`（见 `docs/STATE.md`、`CHANGELOG.md` `[Unreleased]`）。**
- **文件头版本注释**：源码文件头若带 `// path vX.Y.Z` 注释，只更新本次实际改动文件，**禁止全仓库批量刷写**。
- `CHANGELOG.md` 必须同步：新增条目写在 `[Unreleased]` 或当前版本小节，按 Keep a Changelog 的类目（新增 / 变更 / 修正 / 移除 / 安全 / 构建 / 文档 / 质量保证）归位。
- 不写 `TODO` / `TBD` 占位；不提交未在 `docs/` 登记的新功能或未在 `docs/ARCHITECTURE.md` §15.1 登记的新依赖。

## 9. PR 流程

1. **分支命名**：`feature/*`（新功能）、`fix/*` 或 `bugfix/*`（缺陷）、`hotfix/*`（紧急生产修复）、`release/*`（发布准备）、`docs/*`（纯文档）。
2. **PR 标题**：与提交信息同格式（`<type>: <description>`）。
3. **PR 描述**必须包含：**变更总结**、**动机**（关联的 FR/NFR/R/Q/AC 编号）、**测试说明**（跑了哪些门禁、哪些用例、真机/VM 环境）。若触发降级或阈值调整，必须在此写明并附架构师/主理人确认。
4. **必须通过的检查**：§4.2 的全部阻断门禁（GATE-01/02/03/04/06/07/08）；涉及构建配置或产物时追加 §4.3 的构建矩阵（含反向用例 B5）。
5. **合并策略**：**不做 squash**，保留提交历史便于回滚与追溯；一个 PR 聚焦一件事，避免混入无关重构。
6. 评审关注点（与 `docs/RISKS.md` 对应）：是否绕过策略网关（R-01）、是否引入新依赖或许可证风险（R-10）、是否污染日志/导出（R-12）、是否影响 Win7 兼容性（R-06、R-13）、是否触碰遗留 TODO。
7. 涉及变更需求或架构的 PR：**先改文档再改代码**，并在同一 PR 内让 `docs/PRD.md`、`docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/QA-PLAN.md` 相互一致。

## 10. 文档贡献规范

- 文档统一放 `docs/`；仓库根仅保留约定配置与社区惯例文档；社区健康文件放 `.github/`（**禁止创建 `.github/readme.md`**）。
- 每份文档必须有**文档信息表**（文档路径、产品版本、版本展示 `V0.1.0· build 2612301639`、文档状态、责任人、关联文档），置于 H1 之后、正文之前；长文档（建议 >200 行）附目录。
- **章节层次**：每份文档 H1 唯一（仅文档标题）；H2 为章（`## 1. 标题`）、H3 为节（`### 1.1 标题`）、H4 为子节，**不得跳级**；目录条目与标题文字、锚点逐一对应，锚点随标题同轮更新。
- 需求与验收必须使用既有编号体系引用：`FR-xx`、`NFR-xx`、`R-xx`、`Q-xx`、`AC-xx-y`（其余既有编号为 `T-xx`、`B-xx`、`N-xx`、`E-xx`、`GATE-xx`、`TC-xx`、`D-xx`），不得新造平行编号；`docs/PRD.md` 是唯一需求来源。
- 文档必须标注**状态**：文档信息表的「文档状态」沿用既有标注（如「基线已确认」），交付状态取「已交付 / 规划稿 / 设计期参考 / 社区指南 / 执行约定」；示例与命令必须标注可用里程碑与验证方式（参见 `docs/EXAMPLES.md` 的状态标签约定，如 `【规划示例·M2 后可用】`、`【格式示例·当前不可执行】`），**不得把未实现能力写成已可用**。
- **示例准确性**：可复制示例（JSON / JSONL / 命令行 / 配置 / PowerShell）必须与权威文档逐字一致，并能通过语法校验（JSON / JSONL 示例必须可被标准解析器解析）；配置字段以 `docs/DATA-MODEL.md` §2.9 / §6.2 为唯一权威，命令行参数以 `docs/CLI-REFERENCE.md` 为唯一权威；每个示例标注可用里程碑与核对方法（如「M2 起可用，对照 `docs/DATA-MODEL.md` §2.9 校验字段」）。修改权威文档（配置字段、CLI 参数等）时，必须在**同一轮**同步引用它的 `docs/EXAMPLES.md`、`docs/USER-GUIDE.md` 示例。
- **统一术语写法**：
  - 产品名一律写 `rust-uninstaller`（全小写、连字符）。
  - GUI 栈写 `egui/eframe`；不写 `egui / eframe`、`eframe/egui`。
  - 分发形态「安装版 / 便携版」与运行模式「安装模式 / 便携模式」按语境区分，**不混用**。
  - 核心术语固定为：卸载器、卸载向导、残留项、清理清单、复核窗口、强制卸载、启动项管理、安装追踪器、批量操作、风险分级（`safe` / `caution` / `critical`）。
  - 「回退」用于语言 / i18n 与降级链，「回滚」用于版本发布回退，两者不互换。
  - 第三方参考产品写作 CrystalIDEA Uninstall Tool v3.8.2。
  - 新增术语先写入 `docs/PRD.md` 术语表，再在其他文档使用。
- **文档计数事实**：`docs/` 文档数、全仓库 Markdown 数等计数以当前工作树为准，引用前先核对（当前 `docs/` 16 份、全仓库 Markdown 20 份；工作树共 89 个文件 = 文档侧 23 + M1 首批工程落码 66，口径为 `git ls-files --cached --others --exclude-standard` 实测，`README.md`「仓库结构」为逐文件清单）；新增或删除文档须同步 `README.md` 的文档索引与仓库结构树，并在 `CHANGELOG.md` 记账。
- 变更文档须同步 `CHANGELOG.md`（在 `[Unreleased]` 的「文档」类目补记）；跨文档引用（章节号、文件名）必须逐字核对，文件名统一为 `docs/PRD.md`、`docs/ROADMAP.md`、`docs/RISKS.md`、`docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/QA-PLAN.md`、`docs/USER-GUIDE.md`、`docs/FAQ.md`、`docs/CLI-REFERENCE.md`、`docs/API-REFERENCE.md`、`docs/EXAMPLES.md`、`docs/PROJECT-KICKOFF.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/TASKS.md`、`docs/STATE.md`（`PROMPT.md` 由主理人维护、非产品文档，引用时写 `PROMPT.md`）。
- **禁止占位**：不写 `TODO`、`TBD`、`待补充` 或空表格；不确定的内容写明「存疑 + 验证方法」。
- 繁体中文使用**台湾用语**（設定 / 搜尋 / 網格 / 檔案 / 複製 / 匯入 / 資訊 / 網路），三语词条键集一致（`docs/UI-UX-SPEC.md` §8.1、§8.2）。
- Markdown 格式：表格列数一致、代码围栏成对并标注语言、JSON/XML/CSV 示例须为合法可解析内容（与 `docs/DATA-MODEL.md` §8 一致）。

## 11. Issue 规范

**Bug 报告**请提供以下字段（缺项会被要求补充）：

| 字段 | 说明 |
| --- | --- |
| 版本与 build | 界面页脚或 `log-viewer` 头部显示的 `Vx.y.z· build yymmddhhmm` |
| 系统与架构 | Windows 版本（如 Win11 24H2 / Win7 SP1）+ x86 / x64 / ARM64 模拟 |
| 运行模式与权限 | 安装模式 / 便携模式；是否以管理员运行；是否弹出过 UAC 且结果如何 |
| 复现步骤 | 编号步骤，含触发前的列表分组、筛选与勾选状态 |
| 预期结果 / 实际结果 | 各一句话；涉及清单时说明勾选与风险徽标 |
| 日志片段 | `logs\session-*.log` 相关行**脱敏后**粘贴（去掉用户名、路径中的个人信息、命令行中的参数值） |
| 其他 | 截图（可脱敏）、是否可稳定复现、是否在快照 VM 中复现 |

**功能请求**请提供：要解决的问题（场景）、期望行为、与 `docs/PRD.md` 现有 FR 编号的关系（属于既有需求补充还是新需求）、是否影响 `docs/ROADMAP.md` 里程碑与 `docs/RISKS.md` 风险。

**安全漏洞**：请**不要**公开提交 issue。通过仓库所有者的公开渠道私下联系维护者，说明影响范围与复现条件；修复发布前不要在公开渠道披露细节。

## 12. 合规与许可

- **clean-room**：不复制、反编译或引用参考产品的二进制、资源、文案、图标、私有格式与驱动；提交前自查命名与视觉是否与第三方近似（`docs/PRD.md` §1.4；`docs/RISKS.md` R-08）。
- **第三方依赖**：新增依赖必须为宽松许可证（MIT / Apache-2.0 / BSD 等），并同步 `docs/ARCHITECTURE.md` §15.1 与 SBOM（`cargo cyclonedx`）；`deny.toml` 管理许可证与公告策略（`docs/ARCHITECTURE.md` ADR-007、§15.3）。
- **许可状态**：项目以 **Apache License 2.0** 发布（用户裁决 **D4**，`README.md`「许可」）；仓库根 `LICENSE`（Apache-2.0 全文，版权行 `Copyright 2026 Sut`）与根及三 crate 的 `license = "Apache-2.0"` 已随 M1 工程骨架落盘（T03，`docs/TASKS.md:57`）；第三方依赖许可证白名单由 `deny.toml` 管理（含 `OFL-1.1`、`Ubuntu-font-1.0`），相关疑问先询问维护者。
- **禁止提交**：许可证密钥、Token、密码、真实用户配置（`%APPDATA%`/`%LOCALAPPDATA%` 下的真实 `config.json`）、含个人信息的日志与导出文件、任何来源不明的二进制或驱动。
- **零遥测**：本项目不采集、不上传用户软件清单或使用数据（`AppConfig.telemetry.enabled` 恒为 `false`）；请勿加入任何网络上报逻辑。

---

**相关文档**：`README.md`、`docs/PRD.md`、`docs/ARCHITECTURE.md`（§15 为 M1 落地依据）、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/QA-PLAN.md`、`docs/RISKS.md`、`docs/EXAMPLES.md`。
