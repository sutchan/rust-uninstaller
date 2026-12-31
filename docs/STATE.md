# 项目状态（STATE）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认（执行约定：接力执行的当前状态，只保留最近一轮） |
| 当前里程碑 / 阶段 | **M0 文档基线**（`v0.1.0`）；阶段：技术解阻与实施上下文规格书技术侧完成（T04、T06 已完成；D2/D3/D4/D5/D6/D7/D8/D11/D12 已裁决并回写技术文档，工具链与 `LICENSE` 待工程师落盘） |
| 本轮日期 | 2026-12-30 |
| 责任人 | 主理人（裁决与版本）；执行者（更新本文件） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/ROADMAP.md`、`docs/PRD.md`、`docs/IMPLEMENTATION-SPEC.md`、`docs/ARCHITECTURE.md`、`docs/QA-PLAN.md`、`docs/PROJECT-KICKOFF.md` |

> 本文件只保留**最近一轮**进展；历史轮次压入下方的里程碑摘要。任务清单与完成记录以 `docs/TASKS.md` 为准。

---

## 1. 里程碑摘要

| 里程碑 | 版本 | 状态 |
| --- | --- | --- |
| M0 文档基线 | v0.1.0 | **进行中**（本轮完成 T04 门禁对齐与 T06 架构解阻，见 §2；文档基线 16 份 `docs/*.md`、全仓库 Markdown 20 份、跟踪文件 23 个） |
| M1 列表扫描 | v0.2.0 | 未开始（T01~T16 待执行，T04/T05/T06 已完成；T01/T02/T03 已由 D2/D3/D4 裁决解阻，待工程师落文件） |
| M2~M6 | v0.3.0~v1.0.0 | 未开始（粗粒度任务 T18~T22；`installer/installer.iss` 按 D12 随 M5 的 T21 落地） |

---

## 2. 本轮做了什么（2026-12-30，架构师轮）

1. **T06 架构解阻与三文档同步**：`PlatformProvider`/`DbSink` 签名在 `docs/ARCHITECTURE.md` §7.1/§7.2 与 `docs/API-REFERENCE.md` §3/§4/§6 逐字一致（类图 `DbSink <|.. DbActor`）；`core` 不依赖 `rusqlite`（经 `DbSink` 抽象，`DbActor` 由 `app` 独占）；`apps_cache`/`startup_cache` DDL 增 `source_fingerprint TEXT NOT NULL` 且写入改 `INSERT … ON CONFLICT(id) DO UPDATE`（`docs/DATA-MODEL.md` §6.1/§6.5）；build 号只注入 `APP_BUILD_ID`/`APP_VERSION`、不回写 `VERSION`；`SafePath` 边界与风险分级统一到 `docs/DATA-MODEL.md` §3.3，删除 `critical && locked` 的等级 3 矛盾；`CoreError` 定为唯一错误枚举（N-01）。
2. **T04 QA 门禁编号对齐**：清除 4 处 `GATE-09` 悬空引用；QG-01~QG-08「门禁位置」列按语义重写（性能/兼容/可访问性不再误指 GATE-06/07）；在 `docs/QA-PLAN.md:57` 与 §3.2 说明句确立口径「`GATE-01`~`GATE-08` 只指 §3.2 的 PR 门禁，里程碑门禁见 §8.1，**不设 `GATE-09`**」；§3.2 补 D3 工具缺失「先尝试安装、失败按书面路径降级、不得静默跳过」；TC-PERM-002/004/006/008、TC-SAFE-010/011 与 ENV-15 按 D5/D6 改写；B1 签名断言按 Q-06（M1~M5 未签名 + manifest + sha256，GA 前签名）；修正 §8.1/§5.2 中 SAFE 章节号笔误（SAFE 为 §6.17）。
3. **裁决回写技术文档**：D2 → `docs/ARCHITECTURE.md` §15.2/§15.3（`channel = "1.99"`、`rust-version = "1.99"`）、`.github/CONTRIBUTING.md:59`、`README.md` 前置条件、`docs/IMPLEMENTATION-SPEC.md` §6.1；D4 → `docs/ARCHITECTURE.md` §15.3（`license = "Apache-2.0"`）、`README.md` 许可节、`.github/CONTRIBUTING.md:264`；D5/D6 → `docs/ARCHITECTURE.md` §1.2/§6.6/ADR-006/§14 A-05/§12、`docs/CLI-REFERENCE.md` §3.1（`/internal:apply-op` 整节改为「已废除」）、`docs/API-REFERENCE.md` §3.1（`ElevationProvider` 删 `run_elevated_op`）、`docs/UI-UX-SPEC.md` §4.10/§5.1/§13；D7 → `docs/ARCHITECTURE.md` §5.4/§9.2/§9.4、`docs/DATA-MODEL.md` §2.5/§2.6/§3.4/§4.2、`docs/UI-UX-SPEC.md` §5.2、`docs/API-REFERENCE.md` §2/§5.2；D8/Q-06/Q-08 → `docs/ARCHITECTURE.md` §12/§15.4；D11/D12 → `docs/IMPLEMENTATION-SPEC.md` §6.5/§9.3。
4. **`docs/IMPLEMENTATION-SPEC.md` 技术侧补全**：追加 §6 技术栈与运行环境、§7 代码风格与目录结构、§8 接口/数据模型/异常处理、§9 交付物与验收标准、§10 实施顺序与依赖图，全文 **554 行**（产品侧 §0~§5 未改，文档信息表状态改为「已交付（完整版）」）。
5. **全仓库一致性对齐**：`docs/PROJECT-KICKOFF.md` §7.5 按裁决改写（Q-11 两案并列 → 已裁决方案 A、便携零例外、D7 清单），§4.1/§6.2/§8.1/§8.2 计数同步为 `docs/` 16 份、全仓库 Markdown 20 份、跟踪文件 23 个；行号引用重映射（PROJECT-KICKOFF 153 处、TASKS 25 处、IMPLEMENTATION-SPEC 4 处），`docs/TASKS.md` 已完成区补 T04/T06；`CHANGELOG.md` `[Unreleased]` 补记本轮。
6. **未改动**：`VERSION`、产品版本号 `0.1.0` 与版本展示 `V0.1.0· build 2612301639`、`PROMPT.md`（D9 裁定不改）；未创建 `Cargo.toml`、`rust-toolchain.toml`、`src/`、`LICENSE`；未提交 git（由主理人统一提交）。

---

## 3. 已知坑

1. **无 Rust 工程**：`Cargo.toml`、`Cargo.lock`、`src/`、`tests/`、`rust-toolchain.toml`、`.cargo/config.toml`、`deny.toml` 均不存在；`PROMPT.md` §7.2 的门禁命令一律记为「不可执行（无 `Cargo.toml`）」，此类结果**既不记为通过，也不记为失败**。
2. **工具链 1.99 待工程师落文件（D2 已回写）**：文档三处已统一为 **1.99**（`.github/CONTRIBUTING.md:59`、`docs/ARCHITECTURE.md` §15.2/§15.3、`docs/IMPLEMENTATION-SPEC.md` §6.1）；`rust-toolchain.toml` 与 `Cargo.toml` 的 `rust-version = "1.99"` 尚未创建（T01）。
3. **本机链接与目标缺口（阻塞 T07 起的 `x86_64-msvc` 链接与 i686 构建）**：`rustc/cargo 1.99.0`；已装目标仅 `x86_64-pc-windows-msvc`/`x86_64-pc-windows-gnu`，**缺 `i686-pc-windows-msvc`**；本机有 VS 18 MSVC 14.52 的 `link.exe` 但**缺 Windows SDK**（`kernel32.lib`、`rc.exe` 不存在），故 `x86_64-pc-windows-msvc` 链接会失败。工程师开工须先 `rustup target add i686-pc-windows-msvc` 并安装 Windows SDK（`docs/IMPLEMENTATION-SPEC.md` §6.5）。
4. **门禁工具缺失（D3 已裁决，不阻断开工）**：实测 `cargo llvm-cov`、`cargo deny`、`cargo audit`、`cargo cyclonedx` 四条均 `error: no such command`；缺的是 cargo 子命令而非 rustup 组件（`crates.io` 可达）。先尝试安装，安装失败按 `docs/QA-PLAN.md` §3.2 书面降级并回写，不得静默跳过（`docs/ARCHITECTURE.md:1477`）。
5. **`LICENSE` 未落盘（D4 已裁决 Apache-2.0）**：`LICENSE` 与 `Cargo.toml` 的 `license` 字段由工程师落盘（T03）；落盘前 `README.md` 许可节与 `.github/CONTRIBUTING.md:264` 的 Apache-2.0 表述即为有效口径。
6. **外部环境未验证（D11）**：ENV-01~ENV-16 快照 VM、性能基准机（Win10 x64/SSD/16GB）、Win7 SP1 实机与 RDP 会话未在本机逐项验证；属 `PROMPT.md` §8 的外部依赖，T15/T16 开工前需主理人确认环境（`docs/IMPLEMENTATION-SPEC.md` §9.3）。
7. **M1 不含安装包脚本（D12）**：`installer/installer.iss` 不随 M1 交付，归 M5 的 T21；M1 的打包验证只覆盖四条构建配置的 exe + sha256。
8. **门禁编号已闭环（T04）**：`GATE-09` 字面仅存于 `docs/QA-PLAN.md` 的变更记录、§1.1 口径块（`:57`）与 §3.2 说明句，均为「不设 `GATE-09`」的说明；`GATE-01`~`GATE-08` 仅指 §3.2 的 PR 门禁。
9. **`PROMPT.md` 数值漂移（D9 保留）**：`PROMPT.md:46`「`docs/` 下 12 份文档」、`:146`「期望 12（当前基线）」等旧数字按 D9 不改、不作验收判据；V3 以 `README.md` 文档索引一致为准。

---

## 4. 下一步

- **下一轮第一件事**：按 `docs/TASKS.md` §4 取第一条未完成且未被阻塞的任务 = 工程师 **T01**（工具链版本落地，D2）→ **T02**（门禁工具，D3）→ **T03**（`LICENSE` 落盘，D4），随后进入 **T07** 工作区骨架；T04/T06 已移入 `docs/TASKS.md` §3 已完成区，待 QA 独立复核（Task #4）。
- **需主理人推进**：是否在本机安装 Windows SDK 与 `i686-pc-windows-msvc`（解阻 `x86_64-msvc` 链接与 B2/B4）；确认 D11 的外部测试环境；统一提交本轮文档改动（未提交 git）。
- **下一轮验收**：跑 `PROMPT.md` §7.1 的 V1~V5（V3 以 `README.md` 文档索引一致核对），贴真实输出；§7.2 的命令继续记为「不可执行（无 `Cargo.toml`）」。

---

## 5. 本轮改动文件

| 文件 | 动作 |
| --- | --- |
| `docs/ARCHITECTURE.md` | T06 解阻（§7.1/§7.2 `DbSink`、§8 分层、§8.1 风险表）、D2/D4/D5/D6/D7/D8 裁决回写（§1.2/§5.4/§6.6/§6.7/§9.2/§9.3/§9.4/§12/§13/§14/§15.1~§15.4/§15.7/ADR-001/ADR-006） |
| `docs/API-REFERENCE.md` | §3.1 全表重写（含 `DbSink`、`ElevationProvider` 删 `run_elevated_op`）、§4 `DbActor`、§6.1 `CoreError`、N-01/N-05 与 D7 语义 |
| `docs/CLI-REFERENCE.md` | §3.1 `/internal:apply-op` 改为「已废除」（D6），§2.3/§2.4/§4/§5.1/§6/§7 权限与回写规则同步 |
| `docs/DATA-MODEL.md` | §2.5/§2.6/§3.4/§4.2 按 D7；§6.1/§6.5 `source_fingerprint` + `ON CONFLICT DO UPDATE`；§9 增补 |
| `docs/UI-UX-SPEC.md` | §4.10 提权边界提示、§5.1/§5.2 只读与等级 3 触发、§13 权限验收 |
| `docs/QA-PLAN.md` | T04 门禁编号与语义对齐（§1.1、§2.1/§2.3、§3.2、§3.3、§3.4、§5.2、§6.16/§6.17、§8.1/§8.2、§11） |
| `docs/IMPLEMENTATION-SPEC.md` | 追加技术侧 §6~§10（全文 554 行），文档信息表与目录同步 |
| `docs/PROJECT-KICKOFF.md` | §7.5 裁决回写、§4.1/§6.2/§8.1/§8.2 计数同步、行号引用重映射 |
| `docs/TASKS.md` | T04/T06 移入已完成区；T01/T02/T03 状态按 D2/D3/D4 更新；§7 D2/D3/D4/D11/D12 改已裁决；行号引用重映射 |
| `README.md`、`.github/CONTRIBUTING.md`、`CHANGELOG.md` | 文档计数 16/20/23、MSRV 1.99、Apache-2.0、`[Unreleased]` 补记 |
| `docs/EXAMPLES.md` | 工具链示例改 `channel = "1.99"`（D2） |
| `docs/STATE.md` | 本轮状态（本文件） |

> `VERSION`、版本徽章与页脚 `V0.1.0· build 2612301639`、`PROMPT.md` 均**未改动**；未创建 `Cargo.toml`、`rust-toolchain.toml`、`src/`、`LICENSE`。
