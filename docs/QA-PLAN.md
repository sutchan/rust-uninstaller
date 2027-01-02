# 测试与质量保证方案（QA Plan）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/QA-PLAN.md` |
| 产品版本 | `0.1.0`（文档基线版本，与 `VERSION` 一致） |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认，待开发实施（M0 文档基线已交付；M1 首批落码进行中，见 `docs/STATE.md`） |
| 责任人 | 严过关（QA 工程师） |
| 需求来源 | `docs/PRD.md`（FR-01~FR-14、NFR-01~NFR-08、AC-01-1~AC-14-4 共 56 条验收标准，唯一需求来源） |
| 设计依据 | `docs/ARCHITECTURE.md`（§5 并发、§8 策略网关、§9 子系统、§14 复核 F-01~F-09、§15 M1 启动基线）、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md`、`docs/RISKS.md`（R-01~R-13） |
| 交付边界 | 本文只定义测试策略、质量门禁、测试用例与报告口径，**不包含测试源码**；工作树现已含三 crate 工作区与 `crates/uninstaller-core` 的 61 个单元测试（T07/T08 代码完成），platform/app 的测试与 `tests/fixtures/` 尚未建立（T09~T16），本文中的路径与命令为 M1 起的实施依据 |
| 口径基准 | 版本展示 `V0.1.0· build 2612301639`、里程碑版本序列 `v0.1.0 → v0.2.0(M1) → v0.3.0(M2) → v0.4.0(M3) → v0.5.0(M4) → v0.6.0(M5) → v1.0.0(M6)`，与 `docs/ROADMAP.md` 一致 |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0 | 严过关 | 初版：质量目标、测试策略与测试金字塔、质量门禁（含 `egui_kittest` 与覆盖率口径两项裁定）、测试环境矩阵、测试数据与黄金清单设计、21 个域的用例体系与用例表、缺陷管理与智能路由、里程碑门禁与 GA 检查清单、需求-测试追踪矩阵、报告模板与度量指标 |
| 2026-12-30 | v0.1.0 | 高见远（架构师） | **T04 门禁编号与语义对齐 + 裁决回写**：① 清除 4 处 `GATE-09` 悬空引用（QG-02、L2、L4、L6 改引 §3.3/§3.4/§6.19/§8.1），并在 §1.1 与 §3.2 明确「`GATE-01`~`GATE-08` 仅指 §3.2 的 PR 门禁，里程碑门禁见 §8.1，不设 `GATE-09`」；② QG-01~QG-08「门禁位置」列按语义重写（原多项误指 GATE-06/07）；③ 按 D7 把默认勾选口径统一为 `safe && !locked`（QG-04、§2.3 M2 行、§5.2 第 5 步）；④ 按 D5/D6 改写 TC-PERM-002/004/008、TC-SAFE-010/011 与 ENV-15；⑤ 按 Q-06/D8 改写 B1 签名断言、§3.4 签名行、§8.2 第 8 项；⑥ §3.2 补 D3 工具缺失降级记录要求；⑦ 修正 §8.1/§5.2 中把 SAFE 写作 §6.16 的笔误（SAFE 为 §6.17）；⑧ §8.1 M1 行标注 D11 外部环境依赖 |

---

## 目录

- [1. 质量目标](#1-质量目标)
- [2. 测试策略与测试金字塔](#2-测试策略与测试金字塔)
- [3. 质量门禁](#3-质量门禁)
- [4. 测试环境矩阵](#4-测试环境矩阵)
- [5. 测试数据设计](#5-测试数据设计)
- [6. 用例编号体系与测试用例](#6-用例编号体系与测试用例)
- [7. 缺陷管理](#7-缺陷管理)
- [8. 里程碑测试门禁与 GA 检查清单](#8-里程碑测试门禁与-ga-检查清单)
- [9. 需求-测试追踪矩阵](#9-需求-测试追踪矩阵)
- [10. 测试报告模板与度量指标](#10-测试报告模板与度量指标)
- [11. 与其他文档的一致性](#11-与其他文档的一致性)

---

## 1. 质量目标

质量目标是 `docs/PRD.md` 第 5 章 NFR 的可测量投影：每条目标都绑定一个门禁动作与一条判定阈值，**没有判定方法的目标不视为目标**。

### 1.1 目标与判定口径

| 编号 | 质量目标 | 判定口径 | 阈值 | 依据 | 门禁位置 |
| --- | --- | --- | --- | --- | --- |
| QG-01 | 性能达标 | 8 项指标按 NFR-01 边界测量，取 P95 | 见 §6.18 PERF 域（与 NFR-01 表逐行一致） | NFR-01、AC-01-1、AC-02-1 | §6.18 PERF 域 + §10.2 基准报告；M1 建立基线，M1~M6 每里程碑评审（L5，非 PR 阻断） |
| QG-02 | 跨版本一致 | NFR-02 兼容性矩阵每格冒烟通过，已知降级项登记 | 14 格全绿或登记降级；无未登记崩溃 | NFR-02、R-06、R-13 | §3.4 冒烟 + §6.19 COMPAT 矩阵 + §8.1 里程碑门禁；M1~M6 每里程碑末与 GA 前全量（L6） |
| QG-03 | 权限最小化 | 无静默失败；**asInvoker 形态**下只读能力 100% 可用；写操作 100% 被拦截并有提示；便携模式无任何提权入口（D6） | 静默失败数 = 0 | NFR-03、AC-13-2、AC-13-3、R-05 | §6.16 PERM 域（L4 冒烟）+ §6.17 TC-SAFE-010 + 权限规则 L1 用例随 GATE-03；M1 起 |
| QG-04 | 误删防护零事故 | 破坏性用例执行后受保护路径/键抽样指纹零变化；默认勾选严格等于 `safe && !locked`（D7，且不含受保护发布者/用户排除项） | 受保护项被删数 = 0；越权勾选数 = 0 | NFR-04、AC-05-2、AC-05-3、R-01 | §6.17 TC-SAFE-001/002/014 + 默认勾选式 L1 单测随 GATE-03；M2 起每里程碑 |
| QG-05 | 可用性与无障碍 | 12 个快捷键与全键盘路径可达；33 个语义 id 全部可被自动化定位 | 缺失快捷键 = 0、缺失 id = 0、焦点不可见 = 0 | NFR-05、AC-11-3 | §6.20 UI 域（`egui_kittest`；M1~M2 在 CI 非阻断，见 §3.6）+ 人工无障碍检查；M1 起 |
| QG-06 | 可维护性 | 核心逻辑行覆盖率 ≥80%；用户可见文案 100% 走 i18n 键；无键名裸露 | 覆盖率 <80% 阻断；键名裸露 = 0 | NFR-06、AC-09-1 | GATE-03、GATE-04（阻断）、GATE-05（趋势）+ §6.10 I18N 键裸露审计 |
| QG-07 | 可靠性 | 单源/单项异常不终止主进程；清理与 `/uninstall_service` 重复执行幂等；日志保留最近 10 会话 | 崩溃导致的数据不一致 = 0；重复执行报错 = 0 | NFR-07、AC-05-4、AC-14-4 | §6.21 DB 域 + §6.9 LOG 域 + 幂等 L1 单测随 GATE-03；M2 起 |
| QG-08 | 合规与供应链 | 无已知高危依赖、许可证白名单内、SBOM 归档、零遥测；**GA** 产物已签名（M1~M5 为未签名内部构建，以 manifest 校验 + sha256 归档替代，Q-06/D8） | 高危公告 = 0、GA 签名校验通过、SBOM 归档 | NFR-08、R-08、R-10 | GATE-06 / GATE-07 / GATE-08 + §3.4 冒烟 + §8.2 第 7/8 项；M6（签名门槛在 GA） |

> **门禁编号口径（T04）**：本文件的 `GATE-01`~`GATE-08` **只指 §3.2 的 PR 门禁**（可执行命令，失败即阻断或记趋势）；里程碑级与 VM 级判定归 §3.3 构建矩阵、§3.4 冒烟、§6.18~§6.21 各域与 §8.1 里程碑门禁，**不设 `GATE-09`**（历史引用已全部清除）。

### 1.2 不可接受的缺陷（S1 红线）

出现以下任一情形立即判 S1 并阻断里程碑，不允许带入下一里程碑：

1. 删除受保护路径、受保护注册表分支、受保护服务，或删除非本应用拥有的共享组件（R-01）；
2. 未经用户勾选或确认即执行删除（默认勾选越权、`locked` 项可被勾选、确认对话框 Enter 误触）；
3. 静默失败：写操作失败但界面显示成功、日志无错误码（NFR-03、FR-13 规则 4）；
4. 清理计划顺序违规：未备份即删注册表、未 unpin 即删快捷方式、先删父目录后删子项（ADR-009）；
5. 便携模式向系统注册表/服务写入任何内容（AC-12-1）；
6. 覆盖或上传用户数据、日志出现未脱敏的凭据明文（R-12）；
7. 崩溃级缺陷：扫描任一来源、任一残留项、任一安装包即可导致主进程退出（NFR-07）。

### 1.3 质量指标目标值（M6/GA）

| 指标 | 目标值 | 统计口径 |
| --- | --- | --- |
| 验收标准通过率 | 100%（P0 与 GA 范围 P1/P2 全量） | AC-01-1~AC-14-4 逐条勾选，§6.22 矩阵为准 |
| P0 级未关闭缺陷 | 0 | 缺陷库中 S1/S2 且阻断 GA 的条目为 0 |
| 缺陷逃逸率 | ≤5%（GA 后 30 天内由用户报告的、本应在测试阶段发现的功能缺陷 ÷ 已发现缺陷总数） | 迭代缺陷日志 |
| 核心逻辑行覆盖率 | ≥80% 且不低于上一里程碑（只升不降） | `cargo llvm-cov -p uninstaller-core` |
| 性能回归 | 任一 NFR-01 指标劣化 >15% 即阻断 | 与上一里程碑基准报告同环境同数据集对比 |

---

## 2. 测试策略与测试金字塔

### 2.1 分层策略

产品结构决定分层：`uninstaller-core` 不依赖任何 Win32（ARCHITECTURE §1.2「可测试的核心」），因此**规则与状态机全部下沉到可脱离 Windows 单测的纯逻辑层**，平台层只保留「薄适配 + 契约测试」，UI 层以状态与语义查询为主，端到端与破坏性验证只在 Windows 虚拟机执行。

| 层级 | 范围 | 手段与工具 | 运行环境 | 触发时机 | 是否阻断 |
| --- | --- | --- | --- | --- | --- |
| L1 核心单元测试 | 去重键与 `AppId`、风险分级表、默认勾选、复核树分组、批量合并去重、HTML/XML/CSV 生成与转义/脱敏、i18n 回退链、配置枚举校验、卸载状态机、延迟删除队列排序、CLI 参数解析、错误映射 | `cargo test -p uninstaller-core`，`FakePlatformProvider` 假实现，`Clock` 注入 | 任意平台（含 Linux runner 与开发机） | 每次提交 / PR | 是（GATE-02） |
| L2 平台契约与集成测试 | `PlatformProvider` 各子 trait 的契约一致性、注册表三视图枚举、MSI/Appx 读取、服务/COM/计划任务读写、`ProtectedOps` 策略网关落地、SQLite 迁移与并发、ETW 会话建立 | `cargo test -p uninstaller-platform` + 契约测试套件（同一套断言跑 `WindowsProvider` 与 `FakePlatformProvider`）；Windows runner | Win10 x64 实机/VM；部分用例在 Win7/Win8.1 VM | 每次 PR；VM 用例按里程碑 | 是（GATE-02）；VM 用例按 §8.1 里程碑门禁判定 |
| L3 UI 状态与快照测试 | `app-shell` 状态矩阵、对话框状态机、复核树勾选状态、3 个语义 id 定位不变量（共 33 个）、快捷键作用域、主题 token 切换、语言即时重绘 | `cargo test -p uninstaller-app` + `egui_kittest`（dev-dependency，裁定见 §3.6） | Windows runner（导入期非阻断执行）；本地开发机 | 每次 PR（结果记录，见 §3.6 阻断策略） | 分阶段，见 §3.6 |
| L4 Windows 端到端 | 合成安装包全流程：列表 → 卸载向导 → 残留复核 → 清理 → 日志/导出；强制卸载；批量；启动项；安装追踪；便携模式；CLI | 快照虚拟机 + 黄金清单比对（§5.2）；脚本化执行与手工复核结合 | 快照 VM（§4），**禁止在宿主机执行破坏性用例** | 每里程碑回归（M1~M6） | 是（§8.1 里程碑门禁 + §3.4 冒烟） |
| L5 性能基准 | 冷启动、阶段 A、搜索、帧率、主线程阻塞、内存、图标 LRU | §6.17 PERF 域用例 + 报告模板 §10.2；应用内部计时字段 + 外部秒表交叉校验 | 固定基准机（Win10 x64、SSD、16GB）；同机同数据集对比 | M1 建立基线，M1~M6 每里程碑回归 | 是（GATE-07） |
| L6 兼容性矩阵 | NFR-02 逐格冒烟 + 关键路径 | §4 环境矩阵，14 格 | Win7 SP1 x86/x64（含 RDP 会话与 GL 1.1 场景）、Win8.1、Win10 x86/x64、Win11 x64、Win11 ARM64（x64 模拟） | 每里程碑末与 GA 前全量 | 是（§8.1 里程碑门禁 + §6.19 COMPAT） |

**层级比例目标（按用例数）**：L1 ≈ 55%、L2 ≈ 20%、L3 ≈ 10%、L4/L5/L6 ≈ 15%。L1 必须是数量与自动化的主体——任何落在 L4 才能验证的规则，先问「能否下沉到 core 用假实现验证」，不能下沉的才进 VM 清单。

### 2.2 测试左移

1. **规则先测**：风险分级表（ARCHITECTURE §8.1、DATA-MODEL §3.3）、去重键（DATA-MODEL §3.1）、默认勾选式（DATA-MODEL §3.4）、导出转义（DATA-MODEL §4.4）、CLI 解析（PRD FR-14）在实现前先提交用例，实现以用例通过为完成定义（DoD）。
2. **契约先行**：`PlatformProvider` 子 trait 落地前先写契约测试夹具，Windows 实现与假实现共用同一套断言，避免「只在真机才发现行为差异」（R-06）。
3. **评审前置**：`docs/` 任一需求或设计变更经 QA 评审「是否可测、判定方法是什么」后再进入实现；PR 评审清单固定检查：是否新增 AC、是否更新本文件 §6 与 §9、是否新增未登记风险。
4. **fixtures 库化**：合成安装包与黄金清单在 M1 一次建立，M2~M6 复用；新增用例优先复用夹具，不新增一次性脚本（§5.3）。
5. **缺陷回流**：每个 S1/S2 缺陷关闭时必须补一条可回归用例，用例 ID 登记在缺陷单与 §6 用例表中。

### 2.3 各里程碑准入与准出

| 里程碑 | 准入（开始前必须满足） | 准出（退出条件，与 `docs/ROADMAP.md` §3 对齐） | 本轮回归范围 |
| --- | --- | --- | --- |
| M1 / v0.2.0 | 本文件评审通过；CI 门禁 GATE-01~GATE-06 在空工程上跑通（允许 0 用例通过但命令链有效）；基准机与数据集就绪 | 阶段 A 与冷启动达标（缓存命中 ≤2s、阶段 A ≤3s、首次无缓存 ≤8s 记基准）；四类分组计数正确；AC-01-1~AC-01-4、AC-02-1~AC-02-4、AC-03-1~AC-03-3、AC-13-1~AC-13-3 通过；Win7/Win8.1/Win10/Win11 冒烟并登记降级项；对比度逐 token 复核完成（UI-UX-SPEC §7.1）。**外部依赖（D11）**：ENV-01/02/03/05/06/07/08/09 的快照 VM 与 Win7 实机若在本轮缺失，对应格记为「外部环境未验证（D11 已知坑）」并写入 `docs/STATE.md`，**不得记为通过**；其余门禁照常判定 | L1 全量、L2 契约、L5 建立基线、L6 首轮冒烟 |
| M2 / v0.3.0 | M1 无 S1/S2 未关闭 | AC-04-1~AC-04-4、AC-05-1~AC-05-5 通过；默认勾选严格等于 `safe && !locked`（D7）；取消勾选零删除且日志可查；损坏卸载器/超时/权限不足/占用四类异常有提示与日志；延迟删除重启后可复核；回归中系统关键路径零误删 | L1 全量、L2 写操作契约、L4 卸载向导与残留清理、L5 |
| M3 / v0.4.0 | M2 退出条件达成 | AC-06-1~AC-06-4、AC-07-1~AC-07-4、AC-08-1~AC-08-4 通过；不调用任何 `UninstallString`；unpin 在文件删除前且有日志；批量合并计数准确；`Batch Remove Entries` 零副作用；HTML 无卸载命令明文、XML 可解析 | L1~L2 全量、L4 强制/批量/导出、L6 回归 |
| M4 / v0.5.0 | M3 退出条件达成；Win7 托盘最小样例验证结论已出（R-13） | AC-10-1~AC-10-4、AC-11-1~AC-11-5 通过；禁用状态在 Win8+ 与任务管理器一致、Win7 按托管口径验证；`Traced` 与追踪残留可展示；ETW 不可用给出降级提示不崩溃；`/uninstall_service` 幂等 | L1~L2 全量、L4 启动项与追踪、L6（含 Win7 RDP） |
| M5 / v0.6.0 | M4 退出条件达成 | AC-09-1~AC-09-4、AC-12-1~AC-12-4、AC-14-1~AC-14-4 通过；便携模式零系统写入；换盘符偏好保留；五个公开参数脚本化验证；单实例互斥；两条构建配置在 Win7~11 矩阵可安装/可运行 | 全量回归（L1~L6） |
| M6 / v1.0.0 | M5 退出条件达成；GA 门槛风险已缓解（§8.2） | 全部 P0 与 GA 范围 P1/P2 验收标准 100% 通过；NFR-01 全指标在基准机达标；无 S1/S2 未关闭；RISKS 高等级风险均已缓解或有经批准的应急预案；版本显示 `V1.0.0· build <yymmddhhmm>` 四处一致 | 全量回归 + 破坏性专项全量 + 兼容性矩阵全量 + 供应链审计 |

### 2.4 快照与破坏性测试纪律（强制）

1. 破坏性用例（删除、强制卸载、服务/驱动操作、注册表清理、延迟删除重启）**只能在快照虚拟机**执行，宿主机只跑只读与纯逻辑用例；
2. 每个破坏性用例执行前先打快照，执行后校验 §6.16 的受保护项指纹清单，再回滚；一轮测试结束后统一销毁可写盘（便携 U 盘用镜像文件挂载）；
3. 合成安装包只允许在命名为 `ru-qa-<阶段>-<序号>` 的 VM 中安装，测试数据一律带 `ru-qa-` 前缀，避免与真实卸载键混淆；
4. 破坏性用例必须成对记录「执行前快照编号 + 执行后指纹比对结果」，否则该用例视为未执行。

---

## 3. 质量门禁

门禁命令与 `docs/ARCHITECTURE.md` §15.3 完全对齐；本节额外给出成功判据、失败处置与两项裁定的执行口径（§3.6 `egui_kittest`、§3.7 覆盖率范围），两项裁定均已由架构文档同步采纳（commit 630b852）。

### 3.1 本地提交前（非阻断，建议接入 pre-commit）

```text
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p uninstaller-core
```

### 3.2 PR 门禁（阻断，与 ARCHITECTURE §15.3 一致）

> 本节的 `GATE-01`~`GATE-08` 是**唯一可执行门禁编号**；里程碑 / VM 级判定在 §3.3、§3.4 与 §8.1，不使用 `GATE-09`（T04 已清除旧引用）。

| 门禁 | 命令（Windows runner） | 成功判据 | 失败处置 |
| --- | --- | --- | --- |
| GATE-01 格式 | `cargo fmt --all -- --check` | 退出码 0，无 diff | 开发者本地 `cargo fmt --all` 后重提 |
| GATE-02 静态检查 | `cargo clippy --workspace --all-targets -- -D warnings` | 退出码 0（告警即失败）；`unwrap_used`、`undocumented_unsafe_blocks` 为 deny 级 | 修复代码；确需放开须架构师批准并在 PR 说明 |
| GATE-03 单元与集成测试 | `cargo test --workspace` | 全绿；原则上不允许新增 `#[ignore]`（历史保留项须在用例表标注原因）；确需排除时按 §3.7 第 3 条与 `docs/ARCHITECTURE.md` §15.3 口径第 4 条——`#[ignore]`/`#[cfg(not(windows))]` 排除行数超过该 crate 总行数 15% 须架构师书面确认（PR 说明或评审记录），否则不得合并 | 复现 → 判定是源码缺陷还是测试缺陷（§7.2） |
| GATE-04 覆盖率（核心） | `cargo llvm-cov -p uninstaller-core --fail-under-lines 80` | 行覆盖率 ≥80% 且不低于上一里程碑 | 补用例或说明；禁止用 `#[cfg(test)]` 排除实现代码刷分 |
| GATE-05 覆盖率（平台/应用，趋势，**不阻断**） | `cargo llvm-cov -p uninstaller-platform --fail-under-lines 60`、`cargo llvm-cov -p uninstaller-app --fail-under-lines 40`，在 CI 中以 `continue-on-error: true` 执行（或去掉 `--fail-under-lines`、改由 CI 脚本解析 `--json`/`lcov` 输出自行比对） | **只统计趋势、不参与本次构建成败判定**；结果写入里程碑评审记录并归档 lcov（阻断策略见 §3.7） | 未达线时输出缺口清单（缺哪些规则句、由谁补），不阻塞合入 |
| GATE-06 依赖合规 | `cargo deny check`（许可证 + 公告，`deny.toml`） | 无被拒许可证、无高危公告、无重复未归并版本 | 替换或升级依赖；必要时按 ADR-007 报主理人裁定 |
| GATE-07 已知漏洞 | `cargo audit` | 无漏洞（或有记录在案的缓解说明并由主理人批准） | 同上 |
| GATE-08 SBOM 与产物 | `cargo cyclonedx` 生成 SBOM；归档 `Cargo.lock`、exe、sha256 | 归档齐全、版本号与 `VERSION` 一致；**SBOM 归档位置（架构师裁定，2026-12-31）：`/reports/sbom/<crate>.cdx.json`**（`/reports/` 已在 `.gitignore`，属长期产物、不入库；`cargo cyclonedx` 默认写各 crate 目录，须由 CI 步骤归位后再判定） | 补齐后重跑 |

> **工具缺失的统一处置（D3 裁决，适用于 `cargo llvm-cov` / `cargo deny` / `cargo audit` / `cargo cyclonedx`）**：先「尝试安装（`cargo install <tool>` 或 `cargo binstall <tool>`）；安装失败则按下面的书面降级路径处理」，当轮 PR 必须写明缺失工具、已执行的替代检查与降级结论，并回写本节与 `docs/ARCHITECTURE.md` §15.3（**不得静默跳过、不得以「工具没装」直接判通过**）。架构师实测（2026-12-30）：`cargo llvm-cov`/`deny`/`audit`/`cyclonedx` 在本机均未安装，`crates.io` 可达（安装路径可用）；`i686-pc-windows-msvc` 目标缺失且缺 Windows SDK（`kernel32.lib`/`rc.exe`），B2/B4 的 `i686` job 与需要链接的 job 暂不可跑（详见 `docs/STATE.md` 已知坑）。**工程师实测（2026-12-31，T02）**：`cargo install --locked cargo-llvm-cov cargo-deny cargo-audit` 失败（`error: error calling dlltool 'dlltool.exe': program not found` → `could not compile windows-sys (lib)`，退出码 101；gnu host 缺 binutils、msvc 缺 Windows SDK）；改由 GitHub Release 预编译二进制装入 `~/.cargo/bin` 后四条均可执行：`cargo llvm-cov --version` → `cargo-llvm-cov 0.9.4`、`cargo deny --version` → `cargo-deny 0.22.3`、`cargo audit --version` → `cargo-audit-audit 0.23.0`、`cargo cyclonedx --version` → `cargo-cyclonedx-cyclonedx 0.5.10`；`cargo deny --offline check` 退出 0（`advisories ok, bans ok, licenses ok, sources ok`，advisory 库为 2026-12-14 本机缓存 `2aa72f0`，因 git 拉取 advisory-db 在本机超时改用离线缓存）、`cargo audit --no-fetch` 退出 0（4 条 unmaintained 告警：paste、zbus_names、zvariant、zvariant_derive，无漏洞告警）；`cargo llvm-cov -p uninstaller-core` 报 `error[E0463]: can't find crate for profiler_builtins`（`x86_64-pc-windows-gnu` 的 std 不含 profiler_builtins，`x86_64-pc-windows-msvc` 缺 Windows SDK 无法链接），覆盖率无法实测，按下方降级顺序第 ③ 条处理并记入 `docs/STATE.md` 已知坑。**工程师实测（2027-01-02，覆盖率解阻）**：根因是 **host 工具链**无 `profiler_builtins`——`1.99`（gnu host）下 `-C instrument-coverage` 连 build script 都编译不了；改用本机已装的 `stable-x86_64-pc-windows-msvc`（rustc 1.99.0，同一版本，自带 `llvm-tools`）作 host、`--target x86_64-pc-windows-msvc` 后**覆盖率可实测**：`cargo llvm-cov -p uninstaller-core --target x86_64-pc-windows-msvc --fail-under-lines 80` 退出 **0**，core 行覆盖 **85.70%**（4765 行，region 87.91%、function 79.85%）；`-p uninstaller-platform` 行覆盖 **80.21%**（建议 60%）；`-p uninstaller-app` 行覆盖 **78.20%**（建议 40%；前提是本机 SDK `shared` 头残缺，用官方 `Microsoft.Windows.SDK.CPP` NuGet 包补齐 `winapifamily.h` 等 304 个头放到 `.tmp\sdk-include` 供 `vswhom-sys` 编 C）。故 **GATE-04 判定为通过（core 85.70% / platform 80.21% / app 78.20%，均高于各自门槛）、GATE-05 建立首次趋势基线**；`--features sqlite` 亦在同一环境跑通（`apps_cache_ddl_has_source_fingerprint_and_upsert_is_idempotent` 通过，platform 23 passed），并修出 4 处从未被编译过的真实错误（见 `docs/STATE.md`）。

> 降级约定（与 ARCHITECTURE §15.3 一致）：`cargo llvm-cov` 依赖 `llvm-tools-preview` 组件。若 runner 无法安装该组件，**降级顺序**为：① `cargo llvm-cov` 但去掉 `--fail-under-lines`、改由 CI 脚本解析 `--json`/`lcov` 输出判定阈值；② `cargo tarpaulin`（仅覆盖 `uninstaller-core`）；③ 最终降级为「覆盖率不进阻断门禁，M1~M6 每次里程碑评审人工核对趋势报告」。**任何降级必须在当轮 PR 说明并回写本节与 ARCHITECTURE §15.3，不得静默跳过。**

### 3.3 构建矩阵门禁（`{i686, x86_64} × {manifest-installed, manifest-portable}`，4 个 job）

| job | 命令 | 产物与断言 |
| --- | --- | --- |
| B1 `x86_64` + 安装模式 | `cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc` | `rust-uninstaller.exe`；`mt.exe`/资源校验嵌入的 manifest 为 `requireAdministrator`；**签名断言按 Q-06/D8**：M1~M5 为未签名内部构建，断言改为「产物 sha256 已生成并归档 + manifest 级别正确」，**有签名时**（GA 阶段或本地已配置证书）追加 `signtool verify /pa /v` 通过 |
| B2 `i686` + 安装模式 | `cargo build --release -p uninstaller-app --target i686-pc-windows-msvc` | 同上（32 位）；断言无仅 64 位可用的导入 |
| B3 `x86_64` + 便携模式 | `cargo build --release -p uninstaller-app --target x86_64-pc-windows-msvc --no-default-features --features manifest-portable` | `rust-uninstaller-portable.exe`；manifest 为 `asInvoker`；便携 zip 内含 `portable.flag` |
| B4 `i686` + 便携模式 | `cargo build --release -p uninstaller-app --target i686-pc-windows-msvc --no-default-features --features manifest-portable` | 同上（32 位） |
| B5 反向用例（阻断） | `cargo build -p uninstaller-app --features manifest-installed,manifest-portable` | **必须失败**（`build.rs` 报互斥错误，ARCHITECTURE §15.4）；若成功则判为构建配置缺陷 |
| B6 版本一致性 | `build.rs` 校验 + 脚本断言 | 根 `VERSION`、`[workspace.package].version`、`APP_VERSION`、`APP_BUILD_ID` 一致；不一致构建必须 `panic!` |

- 4 个 job 每个产出 exe + sha256 校验值，并与 SBOM 一并归档（ARCHITECTURE §15.4）。
- **M1 构建矩阵实测（2027-01-01，工程自检）**：本机装的是 **MSVC BuildTools 14.44.35207（仅 Hostx64 toolset + `lib\x64`）**，**没有 Windows SDK/UCRT**（`C:\Program Files (x86)\Windows Kits\10` 不存在，8.1 只剩 `References`）。实测口径：`RUSTUP_TOOLCHAIN=1.99`、`RUSTFLAGS="-C target-feature=+crt-static"`、`CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=<BuildTools>\Hostx64\x64\link.exe`、`LINK=/LIBPATH:"<BuildTools>\VC\Tools\MSVC\14.44.35207\lib\x64"`。结果：**B1 通过**（`target/x86_64-pc-windows-msvc/release/rust-uninstaller.exe`，10 887 680 B，sha256 `6d02aea53677d73213f2da6999f1058f3c68c923f88d7d27b910671479698fe1`，启动冒烟窗口正常、353 条真实数据），**B3 通过**（`--no-default-features --features manifest-portable` 构建成功，同一 exe 路径覆盖）；**B2/B4 受阻**——i686 链接报 `LNK2001: 无法解析的外部符号 _memcpy`，根因是 MSVC 安装未带 `lib\x86`（32 位运行库），**不是 SDK 问题**；**manifest 断言未满足**——`embed-resource` 因缺 `rc.exe` 跳过资源编译（`cargo:warning` 已记录），两个产物均为**未嵌入 manifest/图标**的裸 exe，故 B1/B3 的「manifest 为 requireAdministrator / asInvoker」一项**当轮不记为通过**（该缺口已于 2027-01-02 修复闭合，见下条）；B5/B6 见 `docs/STATE.md` §2（B5 按预期失败、B6 版本一致）。
- 结论：**B1/B3 的「可构建 + 可运行 + manifest 级别正确 + sha256 归档」全部成立**（manifest 已嵌入，无需 Windows SDK）；32 位 matrix（B2/B4）已于 2027-01-02 闭合（见下条），故 §8.1 M1 行的「B1~B4 构建通过」判**通过**。
- **manifest 嵌入闭合（2027-01-02，修复根因后通过）**：真实根因有两层：① `resources/app.rc` 从未写 `RT_MANIFEST`（只有图标 + VERSIONINFO）；② `app.portable.manifest` 的**XML 注释里出现连续两个连字符**（`--no-default-features --features …`），XML 规范禁止 `--` 出现在注释内，manifest 因此不是合法 XML，Windows SxS 直接报「无效的 Xml 语法」而拒绝创建进程。逐字节核验证明 `windres -c 65001` 的 raw 嵌入**不改写 manifest 字节**（`.rsrc` 里 2103 B 与源文件完全一致），故与资源编译器/编码无关。修复：`render_rc` 写 `1 24 "<manifest 绝对路径>"`、manifest 注释去掉 `--` 并补「注释不得含 `--`」的警示、`ProductVersion` 改 ASCII 避免转码乱码。实测：B1 产物二进制内含 `level="requireAdministrator"`、B3 含 `level="asInvoker"`（各 10 910 208 B），**B1/B3 的 manifest 断言成立**，**无需 Windows SDK**（`rc.exe`/`mt.exe` 不再是本项前置）。
- **B3 便携判据闭合（2027-01-02）**：便携 zip `reports/artifact/rust-uninstaller-portable-0.1.0-x86_64.zip`（4 464 622 B，sha256 `9b21251857f1ffc13461459d23cbedf7294977b8d74bafb3d9213e43c6ccf72a`）内含 `rust-uninstaller-portable.exe`（10 910 208 B，sha256 `ae1df20d2cd57949c01792b12ccbc93640687366d068d89d71cd7d429ceaf3cd`）+ `portable.flag`；解压启动冒烟：窗口出现、标题 `rust-uninstaller 0.1.0`、`CloseMainWindow` 正常退出（`exited=True`，退出码 0），并在 `<exe_dir>\data\config.json`（1285 B）落盘——**FR-12 便携相对路径端到端成立**。
- **归档产物（2027-01-02 复跑）**：GNU release `rust-uninstaller-0.1.0.exe`（10 088 448 B，sha256 `64d1a4adb0e4d6d7629498a33aebf0929f9a9d27e18aeb71f0a4bf4b3130cd42`，同样嵌入 manifest 且启动/退出正常）、B1 `d6d52cd5d0e8caf395d69a72392577079d423e302e95ff428d78b0e635f8b0d9`、B3 `ae1df20d…f3cd`、便携 zip `9b212518…f72a`，`reports/artifact/sha256.txt` 已 4 行归档。
- **B2/B4 32 位闭合（2027-01-02，实测通过）**：前置是 `rustup target add i686-pc-windows-msvc --toolchain stable-x86_64-pc-windows-msvc`，并改用 **msvc host**（`embed-resource` 走 `E:\Windows Kits\10\bin\10.0.26100.0\x86\rc.exe`，避免 64 位 `windres` 产出 x64 COFF 导致 `LNK1112`）。配方要点：**不要设全局 `LINK`**——它会被 host build script 继承，把 x86 库喂给 x64 链接（`LNK4272` / `LNK1120 152`），把 x64 库喂给 i686 目标则缺 `_memcpy`（`LNK1120 43`，因 `libvcruntime.lib` 的 x64 版本无该符号，且 `LIBPATH` 顺序优先命中 x64 目录）；正确做法是把三个 x86 目录放进**目标专属** `CARGO_TARGET_I686_PC_WINDOWS_MSVC_RUSTFLAGS="-C target-feature=+crt-static -L native=<VC lib\x86> -L native=<SDK um\x86> -L native=<SDK ucrt\x86>"`，链接器 `Hostx64\x86\link.exe`，`CFLAGS/CXXFLAGS=-I.tmp\sdk-include`。结果：**B2 通过**（`rust-uninstaller-0.1.0-i686-msvc-installed.exe`，9 513 984 B，sha256 `e5774821…3a1e`，`pei-i386`，含 `level="requireAdministrator"`，启动冒烟标题 `rust-uninstaller 0.1.0`、1100×720、355 条真实数据、页脚 `V0.1.0 build 2701020827`、`CloseMainWindow` 退出码 0）；**B4 通过**（`rust-uninstaller-0.1.0-i686-msvc-portable.exe`，9 513 984 B，sha256 `edf3c715…3524`，`pei-i386`，含 `level="asInvoker"`，`portable.flag` 存在时在 `<exe_dir>\data\config.json`（1285 B）落盘、退出码 0）。`reports/artifact/sha256.txt` 已更新为 6 行。
- **CI 复跑入口（2027-01-02 新增）**：`.github/workflows/build-matrix.yml` 覆盖 GATE-01~03 + B-04 sqlite 测试（`gates` job）、B1~B4 四格矩阵（各自的 manifest 级别断言 + sha256 归档 + artifact 上传）、B5 反向用例（断言构建失败）与 B6 版本一致性。本机等价配方已手工跑通（见上条），**CI 侧尚未在真实 runner 上执行过**，首次运行结论需回写本节。
- **签名策略（Q-06/D8 裁决）**：M1~M5 的构建产物为未签名内部构建，门禁以 manifest 级别校验 + sha256 归档为断言；GA 前再启用 EV 代码签名，并将 `signtool verify /pa /v` 作为 GA 门禁（§8.2 第 8 项）。
- **本机现状（D11 已知坑，2027-01-02 更新）**：B1~B4 在本机均可构建（依赖 `E:\Windows Kits\10` + `E:\Program Files\Microsoft Visual Studio\18\Community` 的 MSVC 14.52，并用 NuGet `Microsoft.Windows.SDK.CPP` 补齐 SDK 残缺的 `shared` 头到 `.tmp\sdk-include`）；**仍缺的只是 CI 侧复跑**——GitHub Windows runner 自带完整 SDK，可直接用标准命令，无需上述绕行。
- `crates/uninstaller-driver` 已在 `[workspace] exclude`，默认不参与任何 job；P3 触发时另行配置，不进入本门禁。

### 3.4 安装与运行冒烟（每里程碑在 VM 执行，见 §4/§6.19）

| 检查 | 方法 | 通过判据 |
| --- | --- | --- |
| 安装包 | Inno Setup 安装 → 运行 → 卸载 | 安装/卸载均成功；卸载后自建计划任务 `\rust-uninstaller\PendingDeleteCleanup` 与可选追踪服务被清理 |
| 便携包 | 解压到 U 盘根目录运行 | 不产生注册表项与服务（AC-12-1） |
| 签名 | `signtool verify /pa /v rust-uninstaller.exe` | **GA 阶段**：签名链有效、时间戳有效；**M1~M5**（未签名内部构建，Q-06）：跳过签名校验，改为核对 `sha256` 归档值与构建产物一致 |
| Defender | `"C:\Program Files\Windows Defender\MpCmdRun.exe" -Scan -ScanType 3 -File <exe>` | 无告警；`Get-MpThreatDetection` 无新增 |
| SmartScreen | 在全新 VM 首次运行未签名/新签名产物 | 记录提示类型；GA 前须为「已知发布者」或记录为 R-10 残余风险 |
| 无网络行为 | 抓包（`pktmon`/防火墙出站审计）30 分钟会话 | 除用户显式触发的浏览器跳转外零出站连接（NFR-08） |

### 3.5 门禁总览（一次提交的完整链路）

```text
提交 → GATE-01 格式 → GATE-02 clippy → GATE-03 test → GATE-04/05 覆盖率
     → GATE-06 deny → GATE-07 audit → GATE-08 SBOM
里程碑/发布追加 → B1~B6 构建矩阵 → §3.4 冒烟 → §6.19 COMPAT 矩阵
M6 追加 → §8.2 GA 检查清单（破坏性全量 + 性能基线 + 供应链 + 签名）
```

### 3.6 裁定①：`egui_kittest = "0.38"` 是否纳入本方案与 CI 门禁

**结论：纳入（采纳为 `uninstaller-app` 的 dev-dependency），但 M1~M2 阶段在 CI 中为非阻断，M3 里程碑评审决定是否升级为阻断。**

理由：

1. **需要**：`app` 层没有任何自动化手段验证状态机与语义 id 可达性时，UI 只能靠人工点检，NFR-05「33 个语义 id 便于定位与自动化测试」与 AC-07-1（选中数与高亮数一致）没有可回归的验证路径；`egui_kittest` 与项目已有的 `accesskit` 特性（`eframe` features 已启用）同源，可在无 GPU 依赖的查询路径下断言控件角色/可访问名，直接复用 `src/ui/ids.rs` 常量表。
2. **隔离**：它是 dev-dependency，只作用于测试，不进入发布二进制；不与 `glow` 渲染后端冲突（不引入 `wgpu` 到产物）。
3. **不阻断的理由**：其图像快照路径依赖渲染后端，在 CI runner 上可能出现与代码质量无关的抖动（字体回退、DPI、抗锯齿差异），阻断会造成假红灯；同时 0.38 与 `eframe 0.38` 的耦合需 M1 实测确认。
4. **升级条件（M3 评审，全部满足才转为阻断）**：① 查询型用例（不含图像快照）在 Windows runner 连续 20 次运行零抖动；② 不引入 `wgpu` 到任何发布产物，仅允许在 dev-only 特性下按需启用；③ `cargo deny check` 通过（MIT/Apache-2.0）；④ 测试代码量不超过其覆盖的 UI 逻辑量（避免为测试而测试）。
5. **使用约束（写入 §6.20 UI 域）**：只做三类断言——语义 id 可达性、交互后状态变化（选中/勾选/禁用）、快捷键作用域的焦点判定；**不做像素级 diff 阻断**；图像快照若使用，仅作为人工评审附件，基线不入阻断路径。

**已由架构同步**：`docs/ARCHITECTURE.md` §6、§15.1 的 `egui_kittest` 行已按上述结论改写为「已由 `docs/QA-PLAN.md` §3.6 确认：纳入为 `uninstaller-app` 的 dev-dependency（`features = ["accesskit"]`）；M1~M2 在 CI 中**非阻断**，M3 里程碑评审后决定是否升级为阻断；**仅测试用途，不得进入发布产物**；只做三类查询型断言，**不做像素级 diff 阻断**」（commit 630b852）。本节结论为生效口径；后续若要变更，须先改 `docs/PRD.md` 再同步本文件与 `docs/ARCHITECTURE.md` §15.3。

### 3.7 裁定②：覆盖率 80% 的适用范围

**结论：80% 行覆盖率仅对 `uninstaller-core` 强制阻断；`uninstaller-platform` 与 `uninstaller-app` 分别按 60% / 40% 统计并进入趋势报告，M1~M5 不阻断，M6 由主理人按趋势决定是否升级平台层为阻断。**

| crate | 门槛 | 是否阻断 | 理由与口径 |
| --- | --- | --- | --- |
| `uninstaller-core` | 行覆盖 ≥80% | **阻断**（GATE-04） | 规则与状态机集中于此（去重、风险分级、默认勾选、导出转义、i18n 回退、配置校验、CLI 解析、状态机），全部可在任意平台无依赖单测，投入产出比最高；口径为**行覆盖（lines）**，不做分支覆盖硬指标 |
| `uninstaller-platform` | 行覆盖 ≥60%（建议线） | 不阻断（GATE-05 记录） | 大量代码是 Win32 调用的薄封装与错误码转换，可测性受环境限制；可测部分通过契约测试覆盖，但部分分支只能在特定系统版本触发（Win7 专属分支在 Win10 runner 上不可达）。**不计入豁免的强制项**：`policy` 落地执行端、路径规范化（§8.3）、`pending_delete` 排队与回执逻辑必须由 L2 覆盖 |
| `uninstaller-app` | 行覆盖 ≥40%（建议线） | 不阻断（GATE-05 记录） | 立即模式 GUI 的绘制代码行数占比高但断言价值低；有效覆盖由 L3 的状态/语义断言承担，与行覆盖率不是同一维度，故只作趋势参考 |

补充口径（避免「数字好看但没测到」）：

1. **不统计**：`build.rs`、`main.rs` 入口、`#[cfg(test)]` 模块、生成代码、`resources/*.rc`；
2. **必须计入且不得豁免的规则用例**：DATA-MODEL §3.1（去重键/`AppId` 单测基准 4 例）、§3.2（分组优先级）、§3.3（风险分级 6 条）、§3.4（默认勾选式）、§4.4（转义/脱敏）、§6.1（迁移脚本存在性与幂等）、ARCHITECTURE §15.4（哈希/命名规则）、§15.6（i18n 键规则）——这些规则即使所在 crate 覆盖率超线，用例缺失仍判门禁不通过；
3. `#[ignore]` 与 `#[cfg(not(windows))]` 排除的代码在报告中单列「排除行数」，排除行数超过该 crate 总行数 15% 时须架构师书面确认；
4. 报告口径固定为「lines covered / lines coverable」，不使用「总行数」分母。

**已由架构同步**：`docs/ARCHITECTURE.md` §15.3 已改为三条分 crate 命令（与 §3.2 GATE-04/05 逐条一致）并写入 8 条覆盖率口径（commit 630b852）。其中第 1 条与本 §3.7 结论一致：**仅 `uninstaller-core` 的行覆盖率 ≥80% 阻断（GATE-04）；`uninstaller-platform` ≥60% 与 `uninstaller-app` ≥40% 只出趋势报告、M1~M5 不阻断（GATE-05 以 `continue-on-error: true` 执行并归档 lcov，不参与本次构建成败判定）；M6 由主理人按趋势决定是否将 `uninstaller-platform` 升级为阻断**；§15.3 已无待决项，口径与本文件双向一致。

---

## 4. 测试环境矩阵

所有环境为虚拟机或独立物理机，破坏性用例仅在快照 VM 执行（§2.4）。

| 环境 ID | 系统 / 架构 | 关键配置 | 用途 | 覆盖风险 | 里程碑 |
| --- | --- | --- | --- | --- | --- |
| ENV-01 | Win7 SP1 x86 | 实机/VM，系统默认显卡驱动 | 基础冒烟、注册表三视图、启动项托管禁用、NT Kernel Logger 追踪 | R-06、R-13 | M1 起每里程碑 |
| ENV-02 | Win7 SP1 x64 | 同上，装有厂商显卡驱动（OpenGL ≥2.0） | 完整功能回归基线（旧系统主环境） | R-06 | M1 起 |
| ENV-03 | Win7 SP1 x64 + RDP 远程会话 | 通过 RDP 登录后运行 | GL 能力受限场景：应给出可读错误界面而非白屏/静默退出 | R-13 | M1、M4、M6 |
| ENV-04 | Win7 SP1 x64（仅系统默认 GL 1.1） | 关闭厂商 GL 驱动 | 渲染不可用降级路径（UI-UX-SPEC §5.1 渲染不可用态） | R-13 | M1、M6 |
| ENV-05 | Win8.1 x64 | 启用 Store 能力 | Store 分组、`StartupApproved`、ETW 现代提供者、嵌套 Job | R-06 | M1、M4、M6 |
| ENV-06 | Win10 x64（**基准机**） | SSD、16GB、1000 条/万级数据集、固定分辨率 1920×1080@100% | 性能基准、主力功能回归、L2/L3 自动化 runner | R-09 | M1 起每里程碑 |
| ENV-07 | Win10 x86 | 32 位运行形态 | 32 位构建冒烟、WOW6432Node 视图 | R-06 | M1、M5、M6 |
| ENV-08 | Win11 x64（24H2 或更新） | 深色模式、Microsoft Store 完整 | 深色主题、Store/MSIX、DPI 缩放、`StartupApproved` | R-06、R-09 | M1 起 |
| ENV-09 | Win11 ARM64 | 通过 x64 模拟运行 x64 产物 | 模拟环境一致性；注册表视图与图标提取 | R-06 | M1、M4、M6 |
| ENV-10 | 高 DPI 150% | Win10 x64，缩放 150% | 布局无裁剪/重叠（NFR-05） | R-13（间接） | M1、M5、M6 |
| ENV-11 | 高 DPI 200% | Win11 x64，缩放 200% | 同上；最小窗口 960×600 组合验证 | — | M1、M6 |
| ENV-12 | 便携 U 盘 FAT32 | 真实 U 盘或镜像，写速受限 | 便携模式、WAL 回退 `DELETE`、只读目录场景 | R-05、R-04 | M5、M6 |
| ENV-13 | 便携 U 盘 exFAT | 同上 | 同上；文件时间戳精度差异 | R-05 | M5、M6 |
| ENV-14 | 标准用户（非管理员） | Win10 x64，普通用户组 | 只读浏览、搜索、HTML 导出可用；写操作拦截提示 | R-05 | M1 起 |
| ENV-15 | Win10 x64（UAC 拒绝 / asInvoker 形态） | ① **标准安装版**启动时点「否」→ 进程不被创建（无界面、无只读降级，D5 方案 A）；② **asInvoker 形态**（便携包，或非管理员组成员启动安装版）→ 只读降级、无崩溃、无循环提权 | 权限模型降级验证：拒绝 UAC 后无只读降级（AC-13-1）、asInvoker 形态只读可用与写操作拦截（AC-13-2/13-3）、无循环提权（TC-PERM-001/002/004） | R-05 | M1 起 |
| ENV-16 | 便携目录只读 | ENV-12 上把 `data\` 设为只读/写保护 | 只读运行、配置不落盘、退出提示未保存 | R-05 | M5、M6 |

**环境使用规则**

1. 每个环境首次使用前记录基线快照编号与环境指纹（OS 版本、架构、GL 版本、DPI、管理员状态），写入报告头部；
2. 版本差异只用「能力探测结果」记录，不用「系统版本号」记录（ADR-010）；
3. ENV-03/ENV-04 属负向环境（预期不可正常工作），其「通过」定义为「给出正确且可读的降级提示，不崩溃、不空白」；
4. Win11 ARM64 上不验证内核 minifilter（P3，非本版门槛）。

---

## 5. 测试数据设计

### 5.1 合成安装包（一次制作、全程复用）

| 包 | 格式 | 源与制作方式 | 预定义写入物 | 覆盖需求/AC |
| --- | --- | --- | --- | --- |
| `ru-qa-studio`（Example Studio 2026） | Inno Setup（`installer.iss` 同类脚本） | Inno Setup 6 编译为 `ExampleStudio2026.exe` | 安装目录 `%ProgramFiles%\Example Studio`（含 `cache\`、`logs\`、`unins000.exe`）；卸载键（HKLM 64 位 + 手工镜像到 `Wow6432Node` 以构造双来源）；`Run` 键启动项 1 个；开始菜单与桌面快捷方式各 1；`App Paths\studio.exe`；ProgID `ExampleStudio.Document` + `.exdoc` 关联；`HKCU\Software\Example\Settings` | FR-01、FR-03、FR-04、FR-05、FR-06、FR-08、AC-01-2、AC-05-1~AC-05-3 |
| `ru-qa-notes`（Contoso Notes） | MSI | WiX/`msitools` 或 Inno 生成后转 MSI 均可，固定 ProductCode | 安装目录 `%ProgramFiles%\Contoso Notes`；MSI 产品信息（`WindowsInstaller=1`）；`UserData\*\Products\*\InstallProperties`；服务 `ContosoNotesSvc`（自动启动）；COM `InprocServer32` 指向安装目录 DLL；计划任务 `\Contoso\NotesUpdate`（登录触发）；`HKCU` Run 项 | FR-04、FR-06、FR-11、AC-06-2、AC-10-2 |
| `ru-qa-frob`（Frobnicator） | NSIS | NSIS 3 编译 | 安装目录 `%ProgramData%\Frobnicator`（**共享目录**，用于验证 `caution`）；`HKLM\SOFTWARE\Classes\*\shellex\ContextMenuHandlers\Frobnicator`（外壳扩展）；驱动型服务 1 个（仅 VM 内注册，卸载即删，用于 `critical` 与「驱动需重启」路径）；`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 项 1 个 | FR-06、FR-11、AC-06-2、AC-06-4 |
| `ru-qa-fake-edge` | 轻量安装器（PoC） | 仅写卸载键，名称 `Edge Viewer 2026`、发布者 `Contoso Ltd` | 用于 `rule.forced-only.microsoft-edge` 的**反例** | AC-04-1 补充、FR-04 规则 6 |
| `ru-qa-locks` | 脚本（非安装包） | PowerShell 脚本，运行后常驻占用上述包内文件 | 占位文件锁（构造 `ERROR_SHARING_VIOLATION`） | FR-05 规则 5、AC-05-4、R-04 |

制作约束：所有包名、目录名、键名统一带 `ru-qa-` 或 `Example`/`Contoso`/`Frobnicator` 前缀（clean-room，不复用任何第三方产品名）；不申请联网；卸载/删除动作不触碰系统目录。

### 5.2 黄金清单（golden manifest）与比对方法

**黄金清单**：每个合成包一份 `manifest.json`，列出「安装完成后应存在的全部实体」与「卸载/清理后应消失的全部实体」，字段与 `docs/DATA-MODEL.md` 对齐（`AppExportRow` / `CleanupExportRow` 风格）。

```json
{
  "fixture": "ru-qa-studio",
  "expected_app": { "display_name": "Example Studio 2026", "publisher": "Example Corp", "group": "apps", "version": "1.2.3", "traced": false },
  "files": [ { "path": "%ProgramFiles%\\Example Studio\\cache\\index.dat", "kind": "file", "size_bytes": 1048576 } ],
  "dirs": [ { "path": "%ProgramFiles%\\Example Studio\\cache", "kind": "directory" } ],
  "registry_keys": [ { "path": "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\ExampleStudio2026_is1" } ],
  "registry_values": [ { "path": "HKCU\\Software\\Example\\Settings", "name": "InstallPath" } ],
  "services": [ { "name": "ContosoNotesSvc", "start_type": "auto", "is_driver": false } ],
  "com": [ { "clsid": "{00000000-0000-4000-8000-000000000001}", "inproc_server": "%ProgramFiles%\\Contoso Notes\\notes_shell.dll" } ],
  "associations": [ { "progid": "ExampleStudio.Document", "extension": ".exdoc" } ],
  "shortcuts": [ { "path": "%DESKTOP%\\Example Studio.lnk", "target": "%ProgramFiles%\\Example Studio\\studio.exe" } ],
  "startup": [ { "source": "run_key", "source_key": "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", "name": "ExampleUpdater" } ],
  "scheduled_tasks": [ { "path": "\\Contoso\\NotesUpdate", "trigger": "logon" } ]
}
```

**比对方法（六步，每个 L4 用例固定执行）**

1. 打快照 → 记录 `before` 状态快照（环境指纹）；
2. 安装合成包 → 用采集脚本导出实际清单（注册表枚举、文件存在性、`sc query`、计划任务查询、`Get-ChildItem`）→ 与 `manifest.json` 求差：**安装后缺项 = 夹具缺陷**（先修夹具，不计被测缺陷）；
3. 启动被测程序，执行用例步骤（例如卸载向导 → 默认勾选 → 清理）；
4. 导出程序产出的复核清单 XML 与操作日志，转成与黄金清单同构的行集；
5. 断言三条：① 默认勾选集合严格等于 `safe && !locked` 集合（D7；并已扣除受保护发布者与用户排除项）；② 清理后实际消失集合 ⊇ 用户勾选集合；③ **受保护项抽样子集（§6.17 TC-SAFE-014 清单）无变化**；
6. 记录差异（多删/少删/漏删）与日志错误码，回滚快照。

**差异容忍规则**：允许「少删」（用户未勾选、`failed` 有错误码且有延迟删除记录）；不允许「多删」（删了未勾选或不在清单内的项）与「受保护项变化」。多删一律判 S1。

### 5.3 夹具存放位置（规划路径，M1 落地创建）

```text
tests/fixtures/
  installers/                # 合成安装包与生成脚本（脚本入库，二进制入 releases 或 LFS）
    inno/  msi/  nsis/  scripts/
  golden/                    # 每个包的 manifest.json 与期望清理清单
    ru-qa-studio/manifest.json  cleanup_expected.json
    ru-qa-notes/manifest.json   cleanup_expected.json
    ru-qa-frob/manifest.json    cleanup_expected.json
  json/                      # 纯逻辑夹具，取自 docs/DATA-MODEL.md §8 示例（原样复制并随文档变更同步）
    installed_app_apps.json  installed_app_store.json  startup_entry.json
    cleanup_item_safe.json   cleanup_item_critical_locked.json  cleanup_item_service.json
    trace_session.json       trace_records.jsonl  uninstall_session.json
    uninstall_log_entry.json pending_delete_entry.json  batch_job.json
    export_payload_csv.json  config_default.json  config_invalid_language.json
  db/                        # SQLite 夹具：空库、user_version=1 库、损坏库、user_version=99 库
  export/                    # 转义与注入样本：HTML/XML 特殊字符、CSV 公式注入、超长字段
  bench/                     # 性能数据集生成与校验脚本（§5.5）
  perf/                      # 基准报告（产物，不入库，见 .gitignore 的 /reports/）
```

**约束**：`tests/fixtures/json/` 的纯逻辑夹具与 `docs/DATA-MODEL.md` §8.1~§8.11 的示例**逐字段一致**（不另造字段、不改字段名），文档示例变更时夹具同步更新；夹具目录入库，生成的报告与截图归 `/reports/`（`.gitignore` 已忽略）。

### 5.4 纯逻辑测试夹具来源（引用而非重造）

| 用例类型 | 夹具来源 | 使用方式 |
| --- | --- | --- |
| 条目列表、详情、搜索、排序、分组 | `docs/DATA-MODEL.md` §8.1、§8.2 | 反序列化为 `InstalledApp`；断言 `group`/`source_keys.len()`/`size_unavailable_reason` |
| 风险分级与默认勾选 | §8.4、§8.5、§8.6 | 断言 `risk`/`locked`/`selected` 与 DATA-MODEL §3.3 表逐行一致 |
| 启动项 | §8.3 | 断言 `enabled_mechanism`、`managed_by_tool`、`command_parsed` |
| 追踪 | §8.7、§6.3 JSONL 示例 | 断言合并、追加、`resolved=false` 不入默认勾选 |
| 会话与日志 | §8.8 | 断言 `seq` 递增、`result` 枚举、错误码格式 `0x` |
| 延迟删除 | §8.9 | 断言 `depth` 降序、`native_registered` 不变量 |
| 批量 | §8.10 | 断言合并去重与 `counts` |
| 导出 | §8.11 + §4.2 XML 示例 | 断言 HTML/XML/CSV 字段与转义、无 `uninstall_command` |
| 配置 | §6.2 | 断言默认值与枚举回退 |

### 5.5 基准数据集（性能测试）

| 项 | 设计 |
| --- | --- |
| 千级（冷启动） | 1000 条合成条目，`bench/seed_1k.ps1` 在 `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\ru-qa-bench-*` 下创建 1000 个键（含 `DisplayName`/`DisplayVersion`/`Publisher`/`EstimatedSize`/`InstallLocation`），另有 200 个假 `InstallLocation` 目录用于大小估算 |
| 万级（阶段 A） | 同法创建 10000 条；其中 2000 条含 `InstallLocation`（阶段 B 估算对象），其余仅注册表值 |
| 生成与销毁 | `bench/seed_10k.ps1` 生成、`bench/verify_dataset.ps1` 校验条目数（用于断言分母）、`bench/cleanup.ps1` 精确删除 `ru-qa-bench-*` |
| 校验规则 | 生成后记录 `条目数 / 安装键数 / 估算目录数` 三元组，报告头部必须写明；数据集变更即视为基线失效 |
| 缓存状态口径 | 每次测量标注 `cache: hit / miss / warmed`——`hit` = 上次运行生成 `apps_cache` 且指纹未变；`miss` = 删除 `cache.db` 后首次；`warmed` = 连续运行 3 次后取第 4 次起 |
| 采样与统计 | 每指标 ≥20 次采样（冷启动与阶段 A 各 20 次，另加 3 次预热丢弃）；报告 P50/P95/Max；阈值判定用 **P95** |
| 时间来源 | 应用内部计时（`startup.first_frame_ms`、`scan.phase_a_ms`、`scan.phase_b_ms` 写入日志）+ 外部秒表交叉校验，二者偏差 >15% 时以外部计时为准并记为可疑项 |
| 内存口径 | 任务管理器/`Get-Process` 的 `WorkingSet64` 峰值，采样间隔 200ms，取最大值；图标内存由应用自报（LRU 累计字节） |

---

## 6. 用例编号体系与测试用例

### 6.0 编号体系

格式：`TC-<域>-<三位序号>`。域固定 21 个，与需求域一一对应，便于 §9 追踪矩阵回填与缺陷归因：

| 域 | 全称 | 主要需求 | 用例数 |
| --- | --- | --- | --- |
| SCAN | 应用列表与扫描 | FR-01 | 10 |
| SEARCH | 搜索、筛选与排序 | FR-02 | 6 |
| DETAIL | 详情与跳转 | FR-03 | 7 |
| UNINSTALL | 卸载向导 | FR-04 | 9 |
| LEFTOVER | 残留清理与延迟删除 | FR-05 | 13 |
| FORCE | 强制卸载 | FR-06 | 7 |
| BATCH | 批量操作 | FR-07 | 7 |
| EXPORT | 导出 | FR-08 | 7 |
| LOG | 日志与脱敏 | FR-08、NFR-07、R-12 | 7 |
| I18N | 多语言 | FR-09、NFR-06 | 8 |
| THEME | 主题与视觉 | FR-09、NFR-05 | 6 |
| TRACE | 安装追踪器 | FR-10 | 11 |
| STARTUP | 启动项管理 | FR-11 | 11 |
| PORTABLE | 便携模式与只读目录 | FR-12 | 7 |
| CLI | 命令行与单实例 | FR-14 | 9 |
| PERM | 权限与 UAC | FR-13、NFR-03 | 8 |
| SAFE | 安全与破坏性专项 | NFR-04、R-01 | 14 |
| PERF | 性能基准 | NFR-01 | 9 |
| COMPAT | 兼容性矩阵 | NFR-02、R-06、R-13 | 8 |
| UI | 快捷键、无障碍与语义 id | NFR-05 | 11 |
| DB | 存储、并发与可靠性 | NFR-07 | 9 |

**图例**：`核心` = 可在 `uninstaller-core` 单测（L1）；`平台` = L2；`UI` = L3；`VM` = L4/L6（仅在快照虚拟机执行）；「关联」列格式为「需求 / 风险 / 里程碑」。

**用例总量 184 条**（21 个域，见上表；其中 TC-LEFTOVER-013 为 2026-12-31 登记的 D7 `partial_path` 用例）；56 条验收标准的逐条映射见 §6.22，需求/风险维度的映射见 §9。

### 6.1 SCAN 应用列表与扫描（FR-01）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-SCAN-001 | VM 已装 `ru-qa-studio`，并手工镜像同应用卸载键到 `Wow6432Node` | 启动 → F5 → 查看四组计数与该条目来源标签 | 四组计数之和等于去重后条目总数；该应用仅 1 行；来源标签数 = 2（HKLM 64 位 + Wow6432Node） | 核心 / AC-01-2、FR-01 规则 3 / R-01 / M1 |
| TC-SCAN-002 | `tests/fixtures/json/installed_app_*.json` | 连续两次调用扫描归一化+去重（假数据源），比对 `id` | 同一输入两次得到完全相同的 `AppId`；重启后列表排序与选中态不跳变 | 核心 / FR-01 规则 3、NFR-06 / R-07 / M1 |
| TC-SCAN-003 | 参数化夹具：`pc:{GUID}` / `loc:路径` / 无锚点 三组 | 按 DATA-MODEL §3.1 单测基准 4 例执行（大小写与空白差异、同名不同锚点、中文名+空发布者、含 `U+200B`/全角空格/`U+001F`） | 4 例全部通过：同锚点归并、异锚点分离、不 panic、无分隔符注入 | 核心 / FR-01 规则 3 / R-01 / M1 |
| TC-SCAN-004 | VM 预置 1 个损坏卸载键（值类型错误）与 1 个非 UTF-16 可读名称 | F5 → 查看日志与条目 | 条目仍显示（缺失字段留空）；产生 Warn 日志；扫描无中断，完成率 100% | 核心+VM / AC-01-4 / R-06 / M1 |
| TC-SCAN-005 | 预置安装键指向不存在目录、指向无权限目录各 1 条 | F5 → 查看 `size_bytes` 与详情 | 大小显示「不可用」并带原因；不中断扫描；有 `scan.size_unavailable` 日志 | 核心 / FR-01 异常分支 / R-01 / M1 |
| TC-SCAN-006 | Win7 SP1 环境（无 Appx 能力） | 启动 → 观察 `group-switcher` → 执行 `/store_apps` | Store 组不渲染（或显示「当前系统不支持」）；`/store_apps` 给出明确提示而非报错 | 平台+VM / FR-01 异常分支、NFR-02 / R-06 / M1 |
| TC-SCAN-007 | 造 1 个深度 >8 且条目 >50000 的目录作为安装路径 | F5 → 阶段 B 完成后查看大小 | 命中上限即停止并标记 `size_is_estimated=true`；界面显示 `≈`；无阻塞（主线程 ≤50ms） | 平台+VM / FR-01 规则 4、NFR-01 / R-09 / M1 |
| TC-SCAN-008 | 夹具含 `InstallDate` = 29 天前 / 30 天前 / 31 天前 | 扫描 → 查看「最近安装」标记与 `filter-bar` 筛选 | 仅 ≤30 天项标记并高亮，且可被「最近安装」筛选命中 | 核心 / FR-01 规则 6 / — / M1 |
| TC-SCAN-009 | 图标源：可执行文件 / 资源 DLL 索引 / 无图标 三种条目 | 滚动列表至可视区 → 查看图标与 `icons\*.png` 与 `icon_cache_key` | 失败项回退分组默认图标并缓存；成功项生成 `<hex16>_<size>.png`；`icon_cache_key` 形如 `sha256:3f9a1c2b7d4e5f60:32` | 平台 / FR-01 规则 5、ARCHITECTURE §15.4 / R-07 / M1 |
| TC-SCAN-010 | 已加载 1000 条列表，焦点在列表中 | 安装/卸载 1 个合成包后触发增量刷新（追踪结束或卸载完成） | 仅受影响行变化，列表不重绘全表、不闪烁；新增/删除条目准确反映 | UI / AC-01-3 / R-09 / M1 |

### 6.2 SEARCH 搜索、筛选与排序（FR-02）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-SEARCH-001 | 万级数据集 | 在 `search-box` 输入 `vscode`、`Visual  Studio Code`、`VISUAL studio` | 均命中 `Visual Studio Code`；不区分大小写；允许多余空白；子序列匹配生效 | 核心 / FR-02 规则 1、AC-02-4 / R-09 / M1 |
| TC-SEARCH-002 | 已有搜索词且结果已过滤 | 按一次 Esc | 搜索框清空，列表恢复当前分组全量；不误关其它对话框 | 核心+UI / AC-02-2 / — / M1 |
| TC-SEARCH-003 | 默认配置 | 修改排序字段与方向、拖动列宽 → 退出 → 重启 | 排序与列宽与退出前一致（`AppConfig.sorting` / `columns` 持久化） | UI+平台 / AC-02-3 / R-07 / M1 |
| TC-SEARCH-004 | 夹具含 traced/最近安装/普通条目 | 依次切换 `filter-bar` 三个开关与四个分组 | 筛选结果与计数一致；切分组保留搜索词与排序；无匹配时显示空态与「清空搜索」 | UI / FR-02 规则 3、4 / — / M1 |
| TC-SEARCH-005 | — | 输入 300 字符 | 截断到 256 并提示；不卡顿、不崩溃 | UI / FR-02 异常分支 / — / M1 |
| TC-SEARCH-006 | 同名不同发布者、含全角与零宽字符的名称 | 输入含全角/零宽/多空格的查询串 | `normalize_name` 归一后仍命中；不产生跨分组误命中 | 核心 / AC-02-4、DATA-MODEL §1 — / M1 |

> **TC-SEARCH-003 端到端实测（2027-01-02，便携 debug 产物 `--features cache,manifest-portable`）**：便携目录 `.tmp\ac02\`，四轮启动/退出：① 首次启动生成默认 `config.json`（`sorting=name/ascending`、`columns.name_px=320`）；② 把 `sorting` 改为 `size/descending`、`name_px=520 / size_px=150` 后重启 —— 界面表头 Size 显示 ▼、列表按体积降序（2.3 GB → 1.0 GB）、Name 列明显变宽，状态栏「已载入缓存 470 条」；退出后 `config.json` 保持该值（未被重置）；③ **点击 Size 表头**（客户端坐标 553,100，Win32 `mouse_event` 注入）→ 方向切到升序，退出后 `config.json` 变为 `size/ascending`（点击 → 界面状态 → 落盘全链路通）；④ 再次重启界面恢复「Size ▲」且列表按体积升序（0 B → 18.5 MB…），`name_px` 仍 520。结论：`AppConfig.sorting` / `columns` 的「界面 ↔ 配置 ↔ 重启」双向持久化成立（AC-02-3 本机闭合）；列宽**拖动**改为 XML 直落等价路径（同一 `set_column_px` → 同一持久化字段），拖动本身仍以 T11 的 `sort-header` 端到端记录为准。截图：`ac02_run2.png`（降序 + 宽 Name 列）、`ac02_run4.png`（重启后升序恢复）。

### 6.3 DETAIL 详情与跳转（FR-03）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-DETAIL-001 | 选中 `ru-qa-studio` | 肉眼比对详情字段与注册表/文件实际值；含估算大小条目 | 字段与源一致；估算项带 `≈` 与原因；`app-version` 展示应用版本（**非**页脚版本） | 核心+UI / AC-03-3、NFR-05 / R-07 / M1 |
| TC-DETAIL-002 | 列表获得焦点，选择有卸载键的条目 | 按 Ctrl+R | 打开 regedit 定位到该键（成功路径）；失败时降级为复制来源键并给提示，**不弹阻断性错误框** | 平台 / AC-03-1 / R-07 / M1 |
| TC-DETAIL-003 | 目标无权限或键路径异常（构造） | 按 Ctrl+R | 走降级路径：复制来源键 + 界面提示；无崩溃、无未处理异常 | 平台 / AC-03-1 / R-05 / M1 |
| TC-DETAIL-004 | 选中 `ru-qa-studio` | 按 Ctrl+E | 资源管理器打开安装目录；目录不存在时提示具体路径与错误码 | 平台 / FR-03 规则 3 / R-05 / M1 |
| TC-DETAIL-005 | 夹具含 `https://example.com`、`ftp://…`、`javascript:…`、`file://…`、缺失 URL 五种 | 分别按 Ctrl+W 并观察 | 仅 `http/https` 打开；其它协议拦截并记 Warn；缺失 URL 时按钮禁用并提示 | 核心+平台 / AC-03-2、NFR-04 / R-12 / M1 |
| TC-DETAIL-006 | 选中条目 | 按 Ctrl+G | 默认浏览器以应用名称执行搜索；`network.browser_jumps_enabled=false` 时提示「已在设置中禁用」 | 平台 / FR-03 规则 5 / R-12 / M1 |
| TC-DETAIL-007 | 构造卸载命令含 `TOKEN=abc123 /password p@ss` 的条目 | 查看详情「卸载命令（脱敏预览）」与日志 | 仅展示 `uninstall_command_sanitized`，敏感参数值为 `***`；详情中不出现明文 | 核心 / FR-03 规则 1、NFR-04 / R-12 / M1 |

### 6.4 UNINSTALL 卸载向导（FR-04）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-UNINSTALL-001 | 快照 VM 已装 `ru-qa-studio` | 选中 → Enter → 六步走完（确认→进程→卸载器→扫描→复核→完成） | 步骤条与状态机一致；每步产物正确；结束时生成结果摘要与完整日志 | VM / FR-04 规则 1、AC-04-3 / R-03 / M2 |
| TC-UNINSTALL-002 | 偏好设置卸载器超时 = 60s | 触发一个不退出（挂起）的合成卸载器，等待超时 | 超时前显示倒计时；出现三选项弹窗：继续等待 / 终止卸载器 / 转为强制删除，三者均可用 | VM / AC-04-2 / R-03 / M2 |
| TC-UNINSTALL-003 | 同上，超时弹窗选择「终止卸载器」 | 确认终止 | `TerminateJobObject` 后 5s 内进程树全部退出（含派生子进程）；退出码被记录；日志含 `timeout` 尝试记录；UI 保持响应 | 平台+VM / FR-04 规则 2、ARCHITECTURE §5.4 / R-03 / M2 |
| TC-UNINSTALL-004 | 卸载器模拟派生 2 个子进程后父进程先退出 | 走完流程 | 子进程仍在 Job 内；终止/回收按 Job 语义执行；孤儿进程计数 = 0 | 平台 / R-03 / M2 |
| TC-UNINSTALL-005 | 构造无 `UninstallString` 条目 | Enter 启动向导 | 自动跳过「运行卸载器」步骤并提示，引导「强制删除」；不报错、不停留空步骤 | 核心+VM / FR-04 异常分支 / — / M2 |
| TC-UNINSTALL-006 | 卸载器返回非 0 但删除了部分文件 | 走完流程 | 提示「部分完成」并继续残留扫描；日志记录退出码；不计为整体失败 | 核心+VM / FR-04 异常分支、R-03 / R-03 / M2 |
| TC-UNINSTALL-007 | 复核清单已生成（`wizard-review-tree`） | 取消勾选 3 项（含 1 项 `safe`）→ 清理 | 两组标题计数准确（`File System (N items)` / `Registry (N items)`）；取消的 3 项零删除且日志记 `skipped-by-user` | VM / AC-04-1、FR-04 规则 4 / R-01 / M2 |
| TC-UNINSTALL-008 | 分别在步骤 ①②④⑤点击取消 | 每步取消后检查界面与日志 | 程序保持可用；已完成动作在结果摘要与日志可见；状态机进入 `Cancelled` 而非卡死 | VM / AC-04-4 / R-03 / M2 |
| TC-UNINSTALL-009 | 目标文件被 `ru-qa-locks` 占用 | Enter 启动向导 | 步骤②列出占用进程名与 PID；「终止并继续 / 跳过相关项 / 取消」行为符合选择；系统保护进程（`explorer.exe` 之外的受保护进程表）按钮禁用并说明 | 平台+VM / FR-04 规则 3、NFR-04 / R-01 / M2 |

### 6.5 LEFTOVER 残留清理与延迟删除（FR-05）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-LEFTOVER-001 | 复核清单 ≥40 项，覆盖三类风险与 `traced`/`heuristic` 两来源 | 打开复核窗口，不触碰勾选框 | 每项含绝对路径或键、来源、`risk-badge`、勾选状态；默认勾选集合**严格等于** `safe && !locked` 集合；`critical` 项全不勾选 | 核心+UI / AC-05-1、AC-05-2 / R-01 / M2 |
| TC-LEFTOVER-002 | 同上 | 勾选 1 项 `caution` → 再勾选 1 项 `critical` | `caution` 触发等级 2 确认（含影响说明 + 需勾选「我已了解风险」）；`critical` 触发等级 3 确认（输入应用名或服务名精确匹配）；确认按钮不默认聚焦；Esc = 取消 | UI / AC-05-2、NFR-04 / R-01 / M2 |
| TC-LEFTOVER-003 | 清单中命中白名单的项（`C:\Windows\System32\…`、`HKLM\SYSTEM\…`） | 尝试勾选 | 勾选框禁用并带锁图标与 tooltip；任何入口（含「全选 safe」、批量模式）都无法勾选；执行后该项未被删除 | 核心+UI / AC-05-3 / R-01 / M2 |
| TC-LEFTOVER-004 | 配置 `exclusions.paths` 加入某测试路径 | 重新打开复核窗口 | 命中项 `locked=true`、不可默认勾选；用户排除列表可增删，内置保护表不可解除 | 核心+UI / AC-05-3、DATA-MODEL §3.4 / R-01 / M2 |
| TC-LEFTOVER-005 | 同一路径同时有追踪记录与启发式命中 | 调用残留引擎合并 | 保留 1 条，`origin=traced`，启发式那条第 `duplicate_of` / `suppressed.traced-duplicate` 记录可追溯 | 核心 / FR-05 规则 1 / R-01 / M2 |
| TC-LEFTOVER-006 | 参数化夹具（每类 `CleanupKind` 各 2 例） | 按 DATA-MODEL §3.3 表逐行断言分类结果 | 首个命中即终止的顺序正确：`protected-hit` → `system-tier` → `shared-or-fuzzy` → `traced-exact` → `install-path-exact` → `heuristic-other`；`locked` 仅由受保护/排除命中置位 | 核心 / FR-05 规则 3、NFR-04 / R-01 / M2 |
| TC-LEFTOVER-007 | 清单含 2 个注册表键 | 执行清理 | 每个键在删除前导出 `.reg`；备份文件名符合 `<seq>-<sha256 前 8 位>.reg`；备份路径写入日志；`.reg` 可双击导入恢复 | 平台+VM / FR-05 规则 6、ADR-008 / R-01 / M2 |
| TC-LEFTOVER-008 | 备份目录设为不可写 | 执行清理 | 该键删除被中止（未删除），日志记 `policy.backup_failed` 级别的 Failure 与错误码；其它项不受影响；界面提示备份失败 | 平台+VM / FR-05 异常分支 / R-01、R-04 / M2 |
| TC-LEFTOVER-009 | 默认 `quarantine_files=false` → 再改 `true` 执行 | 检查 `quarantine\` 目录与日志 | 关闭时零隔离区产物；开启后文本类/小文件（≤8MB）先移入 `quarantine\<session>\` 再删除，删除前记 Info 日志 | 平台+VM / AC-05-5、FR-05 规则 7 / R-01 / M2 |
| TC-LEFTOVER-010 | 便携模式（数据根在 U 盘），目标文件在系统盘（跨卷） | 开启隔离区并清理 | 跨卷时回退「复制 + 校验 + 删除源」，日志记 `quarantine.cross_volume_copy`；复制失败则不删除该文件（保守失败） | 平台+VM / FR-05 规则 7、ARCHITECTURE §8.4 / R-01、R-04 / M2 |
| TC-LEFTOVER-011 | 占用文件 1 个 + 占用目录 1 个（`ru-qa-locks`） | 清理 → 重启 → 查看 `pending-delete-panel` | 文件：`MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)` 已调用（`native_registered=true`）；目录：仅入 `pending_deletes`（`native_registered=false`，`kind=directory`）；重启后兜底任务按 `depth` 降序删除并逐条写回执（`state`、`attempts`、`last_error`）；面板展示可查 | 平台+VM / AC-05-4、FR-05 规则 5、Q-01 / R-04 / M2 |
| TC-LEFTOVER-012 | 已存在 7 天前的隔离会话目录 + 已有 10 份会话 | 再产生第 11 份会话 | 到期项与超量会话被清理；清理前记 Info 日志；`pending_deletes` 中 `state=done` 超 30 天清除、`failed` 保留并提示 | 平台 / AC-05-5、DATA-MODEL §7 / R-04 / M2~M3 |
| TC-LEFTOVER-013 | 构造 1 条 `resolved=false` 的 `TraceRecord`（`partial_path`，如 `C:\Users\??\rel\leftover.dll`）+ 1 条同应用 `resolved=true` 精确命中记录（`C:\Program Files\<App>\leftover.dll`）；风险上下文 `in_target_install_path=true`、`exact_identity=true`；再构造 1 条 `resolved=false` 且命中受保护路径的同类记录（`protected_hit=true`）（D7 落位在扫描/记录解析阶段构造 `CleanupItem` 时写入，见 `docs/TASKS.md:79` T10 行；口径见 `docs/DATA-MODEL.md` §4.2、§3.4） | 以两条正常记录跑「扫描阶段构造清理项 + 勾选汇总统计」（core：`scan::cleanup::cleanup_item_from_trace` / `selection_totals`，对应单测 `scan::tests_d7`），再对受保护路径那条单跑一次 | `partial_path` 项 `origin=traced`、`risk >= caution`（默认 `caution`，`rule_id=risk.partial-path`）、`selected=false`、`locked=false`（可人工勾选并走等级 2/3 确认，未勾选不删除）；同批的已还原精确命中项仍为 `safe` 且默认勾选；`totals.items = 2`（core 侧字段 `SelectionTotals.total`）、`totals.selected = 1`（`partial_path` **计入** `totals.items` 但**不计入** `totals.selected`）；受保护路径的 `partial_path` 项保持 `critical` 且 `locked=true`、`selected=false`（更高风险不被降级） | 核心 / AC-10-3、AC-05-1、AC-05-2、AC-05-3 / R-01 / M2 |

### 6.6 FORCE 强制卸载（FR-06）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-FORCE-001 | 快照 VM 已装 `ru-qa-notes`（MSI），其卸载器可被观测 | Shift+Del → 全流程 | 全程**不执行任何 `UninstallString` / `QuietUninstallString` / `msiexec /x`**；卸载器调用计数 = 0 | VM / AC-06-1 / R-03 / M3 |
| TC-FORCE-002 | 同上 | 打开 `force-removal-dialog` | 分组覆盖 Services & Drivers、COM & Shell Extensions、File Associations、Shortcuts、Scheduled Tasks 及文件/注册表残留分类；条目数与黄金清单一致 | VM / AC-06-2 / R-01 / M3 |
| TC-FORCE-003 | 清单含 2 个已固定到开始菜单的快捷方式 | 执行清理（观察 unpin 与文件删除顺序） | unpin 在**所有文件删除之前**执行（S1 阶段）；成功/失败均有日志；失败记 Warn 且后续删除继续；不写 `Taskband` 注册表键 | 平台+VM / AC-06-3 / R-01 / M3 |
| TC-FORCE-004 | 清单含服务、驱动、系统级 COM 各 1 项 | 查看默认勾选与勾选行为 | 三者默认均不勾选；勾选时触发等级 3 确认（服务/驱动/系统 COM 需输入名称精确匹配）；服务项展示 `service_original_state` 与影响提示 | UI+VM / AC-06-4、NFR-04 / R-01 / M3 |
| TC-FORCE-005 | 服务 `ContosoNotesSvc` 处于运行状态 | 勾选该服务并执行 | 先停止并等待；停止失败则标记需重启并进延迟队列；日志含错误码；不静默跳过 | 平台+VM / FR-06 异常分支 / R-01、R-04 / M3 |
| TC-FORCE-006 | 清单含驱动服务 1 项 | 执行 | 记录原状态并提示影响；驱动需重启时写入延迟队列并在界面提示重启 | 平台+VM / FR-06 规则 4、异常分支 / R-04 / M3 |
| TC-FORCE-007 | 夹具：`Microsoft Edge`（发布者 `Microsoft Corporation`）与 `Edge Viewer 2026`（发布者 `Contoso Ltd`） | 对两条目分别按 Enter/Shift+Del | 前者 `forced_only=true`、无普通卸载入口（自动走强制流程）；后者不命中 `rule.forced-only.microsoft-edge`，仍可走标准卸载 | 核心+UI / FR-04 规则 6、FR-06 规则 5 / R-01 / M3 |

### 6.7 BATCH 批量操作（FR-07）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-BATCH-001 | 列表 ≥10 项 | Ctrl 点选 3 项 → Shift+方向键扩选 → Ctrl+A | 选中数与状态栏「已选 N 项」、`batch-action-bar` 高亮数一致；Ctrl+A 仅作用于当前分组（含筛选后结果） | UI / AC-07-1 / — / M3 |
| TC-BATCH-002 | 选中 3 个含重复残留路径的目标 | 执行 Batch Force Removal | 生成**单一合并去重**复核清单，总条目数 = 去重后集合大小；每条标注 `owner_app_name`；重复项保留 `duplicate_of` 可追溯 | 核心+VM / AC-07-2、FR-07 规则 3 / R-01 / M3 |
| TC-BATCH-003 | 选中 2 项 | 执行 Batch Remove Entries → 比对前后磁盘与注册表 | 前后磁盘文件与注册表键**无变化**；仅列表显示/自定义排除记录变化；确认文案含「不会删除磁盘文件或注册表」 | VM / AC-07-3 / R-01 / M3 |
| TC-BATCH-004 | 选中含 1 个非 Store 项 | 查看 Batch Uninstall 按钮 | 按钮禁用并说明「仅对 Microsoft Store Apps 开放」；全为 Store 项时可用 | UI / FR-07 规则 2、Q-04 / — / M3 |
| TC-BATCH-005 | 选中含 1 个 `forced_only` 项 | 执行批量卸载/批量强制删除 | 该项自动改走强制删除流程，结果记 `RoutedToForceRemoval`；其余项不受影响 | 核心+VM / FR-07 异常分支 / R-01 / M3 |
| TC-BATCH-006 | 选中 5 项，其中 1 项卸载器会失败 | 执行批量并中途取消 | `batch-progress` 显示「已完成 x / 总数 N」与当前目标名；串行执行；失败项汇总不终止其余目标；取消后当前目标完成即停止，已完成部分日志保留 | VM / AC-07-4、FR-07 规则 5 / R-03 / M3 |
| TC-BATCH-007 | 选中 2 项且其中 1 项含服务与驱动 | 批次执行期间的日志与结果 | 每目标内部「先复核再执行」，不并发写同一注册表分支（ADR-009）；结果为成功/失败/跳过计数 | VM / FR-07 规则 3、ADR-009 / R-01 / M3 |

### 6.8 EXPORT 导出（FR-08）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-EXPORT-001 | 列表含中英混排、特殊字符 `& < > " '` 的条目 | Ctrl+S → 导出 HTML → 断网后用浏览器打开 | 单文件可离线打开（无外链资源）；字段完整（Name/Version/Publisher/Size/Installed On/Group/Source/Traced/Recent）；转义正确；无 `uninstall_command` 明文 | 核心+VM / AC-08-1、FR-08 规则 1 / R-12 / M3 |
| TC-EXPORT-002 | 复核清单 47 项（勾选 35 项） | 导出 XML → 解析校验 | 可被 XML 解析器解析（无 DTD）；`totals` 等于各 `application` 小计之和；条目数与 `selected` 状态与复核窗口一致 | 核心 / AC-08-2 / R-01、R-12 / M3 |
| TC-EXPORT-003 | 同上 | 导出 CSV → 检查 BOM 与列 | UTF-8 带 BOM；表头为 `group,name,version,publisher,size_bytes,size_is_estimated,install_date_utc,source,traced,recent_install`；字段含逗号/引号/换行时 RFC 4180 正确转义 | 核心 / FR-08 规则 6 / R-12 / M3 |
| TC-EXPORT-004 | 构造条目标题以 `=1+1`、`+cmd`、`-1`、`@SUM(A1)` 开头 | 导出 CSV | 单元格前插 `'` 阻止公式注入；Excel 打开不执行公式 | 核心 / NFR-04、DATA-MODEL §4.4 / R-12 / M3 |
| TC-EXPORT-005 | 构造 `value_name` / 路径含 `0x00~0x08` 控制字符与引号 | 导出 XML 与 HTML | XML 中非法控制字符被剔除、属性值转义；HTML 不把用户数据拼进 `<style>` 或属性名位置 | 核心 / NFR-04 / R-12 / M3 |
| TC-EXPORT-006 | 导出目标目录设为只读 / 模拟磁盘满 | 选不可写路径导出 | 就地显示错误（含路径与错误码）与建议动作；不关闭对话框、不中断主流程、不崩溃 | 平台 / FR-08 异常分支 / R-05 / M3 |
| TC-EXPORT-007 | 已存在同名导出文件 | 再次导出到同名路径 | 触发等级 1 确认（默认焦点在「取消」）；确认后覆盖成功；提示条含「导出文件包含本机软件清单信息」 | UI / NFR-04、UI-UX-SPEC §4.3 / R-12 / M3 |

### 6.9 LOG 日志与脱敏（FR-08、NFR-07、R-12）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-LOG-001 | 偏好设置为 Info | ① 切到 Debug ② 切到 Warn ③ 各触发一次操作 | 级别切换**即时生效**（无需重启）；各级别输出量符合预期；`log-viewer` 级别过滤同步 | 平台 / AC-08-4 / — / M3 |
| TC-LOG-002 | 清理 1 项会失败的目标（占用文件） | 执行清理 → 查看日志 | 每次「尝试」都有独立条目且含错误码；`attempt` 随重试递增；`seq` 严格递增；失败项必有 Failure 记录 | 核心+平台 / AC-08-3 / R-04 / M3 |
| TC-LOG-003 | 任一会话 | 保存日志文件 → 打开查看头部 | 含产品版本与 build（`V0.1.0· build 2612301639`）、OS 版本与架构、运行模式、是否提权、能力降级清单 | 平台 / AC-08-4、FR-08 规则 3 / R-07 / M3 |
| TC-LOG-004 | 构造命令行含 `password=Abc123`、`token=xyz`、`/p:secret`、`license=AAAA-BBBB`、`serial 123` | 触发相关日志与导出 | 敏感参数值一律替换为 `***`；`/p:`、`/pass`、`license`、`licence`、`activation` 等模式命中；HTML/CSV 仍无卸载命令明文 | 核心 / NFR-04、DATA-MODEL §4.4 / R-12 / M3 |
| TC-LOG-005 | 日志路径含 `C:\Users\Alice\...` | 查看日志与导出文件 | 路径中用户名替换为 `%USER%`；不出现窗口标题；注册表值数据不写入日志正文（仅键路径 + 值名） | 核心 / R-12 缓解 3 / R-12 / M3 |
| TC-LOG-006 | 已有 10 个会话日志 | 再产生 2 个会话 → 检查 `logs\` | 仅保留最近 `logging.retention_sessions`（默认 10）个；轮转上限 ≤8MB/文件；崩溃日志保留最近 10 个 | 平台 / NFR-07 / R-12 / M3 |
| TC-LOG-007 | 模拟日志目录不可写 | 触发多次操作 | 降级为内存缓冲并提示；不崩溃；恢复可写后可重新保存 | 平台 / FR-08 异常分支 / R-05 / M3 |

### 6.10 I18N 多语言（FR-09、NFR-06）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-I18N-001 | 编译期键表 | 单测遍历 `catalog_zh_cn` 与全部 `i18n!` 使用点 | 简中词条覆盖率 100%（每个使用点都有键）；界面无「键名裸露」 | 核心 / AC-09-1、NFR-06 / R-07 / M5 |
| TC-I18N-002 | 从 `catalog_zh_tw` 删除 3 个键、从 `catalog_en` 删除 3 个键 | 分别切到繁中、英文并打开对应界面 | 缺失键回退显示简中（不显示键名、不空白）；回退事件有日志可查；无 panic | 核心 / AC-09-1、FR-09 规则 2 / R-07 / M5 |
| TC-I18N-003 | `config.json` 写入 `"language": "zh_TW"`、`"zh-tw"`、`""`、`"fr"` | 依次启动 | 均回退 `zh-CN` 并记 Warn；原配置备份为 `config.corrupt.<ts>.json`（不静默覆盖） | 核心 / AC-09-3、FR-09 规则 3 / R-07 / M5 |
| TC-I18N-004 | 清空 `config.json` | 分别在 `zh-SG`、`zh-TW`、`zh-HK`、`en-US`、`ja-JP` 系统 UI 语言下首次启动 | 映射为 `zh-CN`、`zh-Hant`、`zh-Hant`、`zh-CN`、`zh-CN`（M5 前不做英文自动切换）；落盘后固定该值 | 平台 / FR-09、UI-UX-SPEC §8.1 / R-07 / M5 |
| TC-I18N-005 | 繁中界面 | 抽检术语表 12 组（设定→設定、搜索→搜尋、网格→網格、文件→檔案、复制→複製、导入→匯入、卸载→解除安裝、启动项→啟動項目、残留→殘留、日志→記錄檔、注册表→登錄檔、主题→佈景主題） | 全部命中；无简繁混用；无「设置/設定」同屏混用 | 核心+UI / AC-09-2、UI-UX-SPEC §8.2 / R-07 / M5 |
| TC-I18N-006 | 夹具含大数值、缺失日期、单复数（0/1/2 项） | 三种语言分别查看状态栏与汇总 | 字节按 1024 进制 1 位小数且估算带 `≈`；日期 `YYYY-MM-DD`；英文 `1 item / 34 items`、中文不区分；百分比不出现「<100% 却显示 100%」 | 核心 / UI-UX-SPEC §8.4 / R-07 / M5 |
| TC-I18N-007 | 主界面与对话框已渲染 | 在 `language-selector` 切换语言 | 全部已渲染文案**即时重绘**（含已打开的对话框），无需重启 | UI / FR-09 规则 5 / R-07 / M5 |
| TC-I18N-008 | 任意语言 | 遍历 UI 全部可见文案（含错误提示、tooltip、banner） | 100% 走 i18n 键；错误文案三段式（现象→影响→建议）；危险按钮用动词；无开发者术语裸露 | UI / NFR-06 / R-07 / M5 |

### 6.11 THEME 主题与视觉（FR-09、NFR-05）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-THEME-001 | — | 在 `theme-selector` 依次切明色 / 暗色 / 跟随系统 | 仅切换 token 表，布局与间距不变；`AppConfig.theme` 持久化；重启保持 | UI / FR-09 规则 4 / R-07 / M5 |
| TC-THEME-002 | Win7 SP1（无系统暗色模式） | 选择「跟随系统」 | 退回明色主题，不报错、不黑屏 | 平台 / FR-09、UI-UX-SPEC §7.1 / R-06 / M5 |
| TC-THEME-003 | Win11，主题设为「跟随系统」 | 在系统设置中切换深浅色 | 应用随系统切换（Win10/11 深色模式）；切换后对比度仍达标 | 平台 / AC-09-4 / R-07 / M5 |
| TC-THEME-004 | 模拟系统主题查询失败 | 启动 | 使用明色主题并记 Warn；不阻塞启动 | 平台 / FR-09 异常分支 / — / M5 |
| TC-THEME-005 | — | 明/暗主题下逐 token 计算对比度（正文/背景、大字号、非文本控件边界、焦点环） | 正文 ≥4.5:1；大号文字 ≥3:1；控件边界与焦点环 ≥3:1；不达标则调整色值（不改 token 语义）并记录结论 | UI / UI-UX-SPEC §7.1 注 / R-07 / M1 |
| TC-THEME-006 | Windows 高对比度主题开启 | 启动并浏览各界面 | 使用系统色、禁用自定义 token；`risk-badge` 仍带文本标签（不依赖颜色）；无对比度丢失 | UI / UI-UX-SPEC §9 / R-07 / M5 |

> **TC-THEME-005 实测记录（2027-01-01，工程自检；QA 复验待做）**：公式为 WCAG 相对亮度 `(L1+0.05)/(L2+0.05)`，落码 `crates/uninstaller-app/src/ui/theme.rs` + 单测 `ui/tests_theme.rs`（5 个用例，`cargo test -p uninstaller-app -- --test-threads=1` 47 passed）。**文本类 12 组全部 ≥4.5**：明色最低 `text.muted`/`bg.surface` = 5.81、`text.secondary`/`bg.surface` = 8.02、`text.primary`/`bg.surface` = 17.08；暗色最低 `state.danger`/`bg.surface` = 5.78、`text.muted`/`bg.surface` = 6.19、`text.primary`/`bg.surface` = 13.15；`accent.on_primary`/`accent.primary` 明 6.09 / 暗 7.68。**非文本边界原值不达标**：`border.default` 明 1.42 / 暗 1.41，`border.strong` 明 1.97 / 暗 2.04 → 按「调整色值、不改 token 语义」把 `border.strong` 改为明 `#7F858F`（3.71 vs surface、3.43 vs base）、暗 `#7A8290`（4.17 / 4.59），并回写 `docs/UI-UX-SPEC.md` §7.1。`border.default` 判定为装饰性 hairline（WCAG 1.4.11 不适用，单测要求 ≥1.3 且弱于 `border.strong`）；`state.disabled_fg`/`state.disabled_bg`（明 2.59、暗 3.08）按 1.4.3 禁用控件豁免。**未闭合**：`border.default` 豁免口径需 QA/主理人确认；高对比度模式（TC-THEME-006）与真机 DPI 复核属 M5。

### 6.12 TRACE 安装追踪器（FR-10）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-TRACE-001 | Win10 x64，标准安装模式，管理员 | 用右键入口或 `/install` 追踪安装 `ru-qa-studio` → 结束后查看列表 | 对应条目显示 `Traced`；卸载复核窗口展示追踪来源残留；`trace\<session_id>.jsonl` 有记录；`trace_sessions.app_id` 已关联 | VM / AC-10-1 / R-02、R-06 / M4 |
| TC-TRACE-002 | Win8.1 x64 | 同上 | 使用 `Microsoft-Windows-Kernel-File` / `-Kernel-Registry` 实时会话；事件可解析；`provider=etw_modern` | VM / FR-10 规则 1、Q-02 / R-06 / M4 |
| TC-TRACE-003 | Win7 SP1 | 启动追踪并安装 | 退化为 `NT Kernel Logger` 独占会话；`provider=etw_nt_kernel_logger`；`degraded=true` 且有降级原因；界面提示「追踪可能不完整」 | VM / Q-02、AC-10-3 / R-06 / M4 |
| TC-TRACE-004 | Win7 SP1，先用其他工具占用 `NT Kernel Logger` | 启动追踪 | 明示「当前系统上追踪不可用（会话被占用）」；不显示为成功、不产生空会话记录；日志含 `E_ALREADY_EXISTS` 类错误码 | VM / AC-10-3、FR-10 异常分支 / R-06 / M4 |
| TC-TRACE-005 | 构造系统策略禁用 ETW（组策略/注册表模拟） | 启动追踪 | 中止追踪并提示原因；不崩溃；日志含降级条目 | VM / AC-10-3 / R-06 / M4 |
| TC-TRACE-006 | 追踪会话中存在无法还原路径的事件（构造） | 结束后查看复核窗口与清单 | 该类记录 `resolved=false` / `partial_path`；**不进入默认勾选集合**；只展示并提示；XML 中不计入 `totals.items` | 核心+VM / AC-10-3、FR-10 异常分支 / R-01 / M4 |
| TC-TRACE-007 | 安装器派生 2 层子安装器 | 完整追踪 | 全部事件归入同一 `session_id`；`parent_id` 指向派生记录；`role=child_installer`；不产生重复条目 | 核心+VM / AC-10-2 / R-06 / M4 |
| TC-TRACE-008 | 已有 `session_id` 的会话（安装器自重启） | 再次以追加模式续接 | `appended_to` 链正确；`seq` 继续递增；**不覆盖已有记录**；重放后条目数不翻倍 | 核心 / AC-10-2、FR-10 规则 4 / R-06 / M4 |
| TC-TRACE-009 | 使用 `/install <setup> /install_log <file>` | 追踪并检查记录 | 日志路径仅作归属参考（`install_log_ref`），不被解析为事件；参数脱敏（`TOKEN=***`） | 平台 / FR-10 规则、DATA-MODEL §2.6 / R-12 / M4 |
| TC-TRACE-010 | `prefer_driver_enhancement=true` 但无签名驱动 | 启动追踪 | 不尝试加载驱动；自动回退 ETW 并提示；`degradations` 含 `DriverUnavailable`；无崩溃、无蓝屏 | 平台+VM / FR-10 规则 2、R-02 / R-02 / M4 |
| TC-TRACE-011 | 便携模式 | 查看右键/托盘/主窗口入口与 `/install` | 入口禁用并说明原因；`/install` 给出明确拒绝而非静默失败 | VM / FR-12 规则 2、AC-12-3 / R-05 / M5 |

### 6.13 STARTUP 启动项管理（FR-11）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-STARTUP-001 | Win10 x64，Run 项 1 个（`ru-qa-studio` 写入） | 切到 Startup 视图 → 查看数据源与字段 | 列出 Run 键、启动文件夹、任务计划启动任务；字段含名称/发布者/命令行/来源/启用状态/图标；UWP 区显示「UWP 启动项可能不完整」 | VM / FR-11 规则 1、AC-11-5 / R-06 / M4 |
| TC-STARTUP-002 | Win10/11，`StartupApproved` 不存在的最初状态 | ① 禁用该项 ② 用任务管理器「启动」页查看 ③ 再启用 | 写入 `StartupApproved\{Run}` 首字节 `0x02`（启用）/ `0x03`（禁用）+ 8 字节零；任务管理器显示一致；互不覆盖 | VM / AC-11-1、Q-10 / R-06 / M4 |
| TC-STARTUP-003 | 构造多种首字节：`0x02`、`0x03`、`0x06`、`0x00`、`0x07` | 逐个读取并打开界面 | 仅 `0x02` 判定为启用、其余非启用；界面标注与实测值矩阵一致；记录 `0x06` 等实测值到 M4 报告；不误判为启用 | 核心+VM / FR-11 规则 3 / R-06 / M4 |
| TC-STARTUP-004 | Win7 SP1 | 禁用某 Run 项 | 界面标注「此系统版本无系统级启停，禁用由本工具托管」；条目从 Run 键移入 `HKCU\Software\rust-uninstaller\DisabledStartup`；重新打开本工具仍显示为禁用；`Run` 键中不再存在；`startup_disabled` 有记录 | VM / AC-11-1（Win7 口径）、Q-10 / R-06 / M4 |
| TC-STARTUP-005 | 任务计划启动项 1 个 | 启用/禁用 | 以任务自身启用状态为准（`put_Enabled`）；任务计划程序中状态一致；无需重启 | VM / FR-11 规则 3 / R-06 / M4 |
| TC-STARTUP-006 | Win10，存在 UWP 启动项 | 启动视图 → 检查提示与日志 | 未识别到 UWP 项时出现「UWP 启动项可能不完整」提示（不得以空白列表表示不存在）；日志可查探测结果 | VM / AC-11-5 / R-06 / M4 |
| TC-STARTUP-007 | Startup 视图已加载 | 新增 1 项 → F5 → 禁用 → 删除 | 新增项 F5 后可见且可再禁用/删除；Shift+Del 删除有二次确认（含来源键与影响说明） | VM / AC-11-2、AC-11-4 / R-01 / M4 |
| TC-STARTUP-008 | Startup 视图，列表焦点 | 依次按 Ctrl+R / Ctrl+E / Ctrl+S / Ctrl+Tab / Shift+Del | 跳来源（注册表/文件夹/任务计划）、打开所在目录、导出 HTML、切回 Uninstaller、删除所选；在 `search-box` 聚焦时均不劫持文本输入 | UI / AC-11-3、AC-11-4 / — / M4 |
| TC-STARTUP-009 | HKLM 启动项，以标准用户运行 | 尝试禁用/删除 | 行显 `limited_access` 灰底 + 锁标记；操作按钮禁用并 tooltip 说明需提权；不静默失败 | VM / FR-11 异常分支、NFR-04 / R-05 / M4 |
| TC-STARTUP-010 | 构造命令行含未展开 `REG_EXPAND_SZ` 变量与解析失败的命令 | 查看列表与详情 | 显示原文（`command_parsed=null`），不空白、不静默丢弃；详情面板可复制完整命令行 | 核心 / FR-11 异常分支 / — / M4 |
| TC-STARTUP-011 | Startup 视图含 ≥5 项 | 多选 → 批量禁用 → 批量删除 | 多选行为与 Uninstaller 一致（AC-07-1 语义复用）；批量结果逐项有日志；失败项不终止其余 | VM / FR-11 规则 4、FR-07 / R-01 / M4 |

### 6.14 PORTABLE 便携模式与只读目录（FR-12）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-PORTABLE-001 | 干净快照 VM（ENV-12），便携包解压到 U 盘 | 运行前后导出注册表与服务清单做差 | 注册表新增项 = 0、服务新增 = 0（差异为空）；无计划任务新增 | VM / AC-12-1 / R-05 / M5 |
| TC-PORTABLE-002 | 同上，配置语言/主题/排序/排除列表后退出 | 更换盘符（U 盘由 `F:` 变 `G:`）后再次运行 | 语言、主题、排序偏好、排除列表完整保留；全部路径为相对数据根 | VM / AC-12-2 / R-05 / M5 |
| TC-PORTABLE-003 | 便携模式 | 查看 `/uninstall_service`、右键「Install & Trace」、追踪入口、`/install` | 全部不可用并给出原因提示；不产生错误对话框阻断 | VM / AC-12-3 / R-05 / M5 |
| TC-PORTABLE-004 | 程序目录只读（ENV-16） | 启动 → 修改设置 → 退出 | 以只读运行不崩溃；`portable-status-bar` 显示「只读运行：设置变更不会保存」；退出提示未保存 | VM / AC-12-4 / R-05 / M5 |
| TC-PORTABLE-005 | U 盘格式化为 FAT32，另备 exFAT | 启动并触发 DB 写入 | `PRAGMA journal_mode` 实际返回非 `wal` 时回退 `DELETE` 并记 Info `db.journal_fallback`；功能不受影响 | VM / FR-12、ARCHITECTURE §9.6 / R-04、R-05 / M5 |
| TC-PORTABLE-006 | 便携模式，构造延迟删除项 | 清理后重启 → 观察 `pending-delete-panel` | 不安装 `\rust-uninstaller\PendingDeleteCleanup`；降级为「下次登录后由本程序执行」并在面板明示「不承诺重启即完成」 | VM / FR-12 规则 2 / R-04 / M5 |
| TC-PORTABLE-007 | 便携模式 | 检查 `portable.flag` 探测、`portable-status-bar` 内容、`HKCU` 写入 | 探测到数据根为 `<exe_dir>\data`；状态条显示数据目录与「不写入系统注册表」；全程 `HKCU` 零写入 | VM / FR-12 规则 1、ADR-004 / R-05 / M5 |

### 6.15 CLI 命令行与单实例（FR-14）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-CLI-001 | 标准安装模式 | 分别执行 `/startup`、`/store_apps` 并记录退出码 | `/startup` 直接进入启动项视图；`/store_apps` 定位 Store 分组（Win7 上提示不支持）；退出码符合约定 | VM / AC-14-1 / R-06 / M5 |
| TC-CLI-002 | 已存在实例 | 执行 `rust-uninstaller.exe /startup` | 参数被转发给现有实例并切换视图；本进程正常退出；不产生第二个窗口 | VM / AC-14-3 / R-06 / M5 |
| TC-CLI-003 | — | 执行 `/UNKNOWN` 与 `/startup /startup` | 未知参数：输出完整用法并返回非零；重复参数以最后一次为准；参数大小写不敏感 | 核心+VM / AC-14-2、FR-14 规则 3 / — / M5 |
| TC-CLI-004 | 服务已安装 | 连续执行 `/uninstall_service` 两次 | 第一次：服务不存在（服务枚举核对）、计划任务 `\rust-uninstaller\PendingDeleteCleanup` 已删除；第二次：提示「服务不存在」并返回 0（幂等） | VM / AC-14-4、AC-10-4 / R-06 / M4~M5 |
| TC-CLI-005 | 服务未安装 | 执行 `/uninstall_service` | 提示「服务不存在」并返回 0；不报错、不弹出错误框 | VM / FR-14 异常分支 / — / M5 |
| TC-CLI-006 | — | 执行 `/install`（缺参数）、`/install C:\not\exist.exe` | 输出错误并返回非零；不启动追踪会话 | VM / FR-14 异常分支 / — / M4 |
| TC-CLI-007 | 运行 `/install <setup> /install_log <file>` 后检查端口 | 会话期间用 `netstat -ano` 与 `Get-NetTCPConnection` 检查监听 | 单实例通信仅用命名管道，**无 TCP/UDP 监听、无出站连接** | VM / FR-14 规则 4、NFR-08 / R-12 / M5 |
| TC-CLI-008 | 便携模式 | 执行 `/uninstall_service` 与 `/internal:pending-cleanup` | 明确拒绝并说明原因；不执行任何服务/计划任务操作 | VM / FR-12 规则 2 / R-05 / M5 |
| TC-CLI-009 | 构造参数转发失败（命名管道被占用/权限拒绝） | 再执行 `/startup` | 提示转发失败并启动新实例；不崩溃、不静默无响应 | 平台 / FR-14 异常分支 / R-05 / M5 |

### 6.16 PERM 权限与 UAC（FR-13、NFR-03）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-PERM-001 | 标准安装模式产物（B1/B2） | 启动并观察系统提示；检查嵌入的 manifest | 启动即触发 UAC（`requireAdministrator`）；`mt.exe` 导出的 manifest 含该级别 | VM / AC-13-1 / R-05 / M1 |
| TC-PERM-002 | ENV-15 ②（asInvoker 形态：便携包或非管理员组成员） | 启动后尝试浏览、搜索、详情、HTML 导出、卸载 | 只读功能全部可用；写操作被拦截并有明确提示（`permission-banner` + disabled + tooltip）；无崩溃、无循环提权；**标准安装版拒绝 UAC 走 TC-PERM-001 的互补分支（进程未创建），不进入本用例** | VM / AC-13-2 / R-05 / M1 |
| TC-PERM-003 | ENV-14（标准用户） | 触碰一切需要写权限的路径（写 HKLM、删系统目录、服务操作） | 每条失败都映射为「操作 + 对象 + 错误码 + 建议动作」；日志含错误码；无静默失败 | VM / AC-13-3 / R-05 / M1 |
| TC-PERM-004 | 便携模式（`asInvoker`） | 逐一点击需管理员权限的动作（写 HKLM、删 `Program Files` 下文件、服务/驱动操作、Win7 托管启动项禁用） | **D6 零例外**：全部禁用并提示「该操作需要管理员权限，请改用标准安装版」；**不生成任何请求文件、不调用 `ShellExecuteExW(runas)`、进程树中不出现第二个 `rust-uninstaller` 进程**；全程无提权子进程 | VM / FR-13 规则 2、FR-12 规则 2、D6 / R-05 / M5 |
| TC-PERM-005 | 组策略禁止提权（模拟） | 启动与执行受限动作 | 明确列出不可用功能清单；不崩溃、不反复弹 UAC | VM / FR-13 异常分支 / R-05 / M5 |
| TC-PERM-006 | asInvoker 形态下自提权被取消/失败（模拟） | 点击「以管理员身份重新启动」后取消 UAC 或策略禁止 | 提示重新启动的具体原因（`ERROR_CANCELLED` 0x800704C7 落日志）；保持只读；不弹模态、不循环提权 | VM / FR-13 异常分支 / R-05 / M5 |
| TC-PERM-007 | 已完成一轮权限用例 | 审计全量日志中所有 `result=failure` 条目 | 每条均含 `error_code` 与 `error_kind`，无 `result=failure` 而 `error_code=null` 的条目（静默失败审计） | 平台 / FR-13 规则 4、NFR-03 / R-05 / M1~M6 |
| TC-PERM-008 | 便携模式 + 受限动作 | 触发受限动作并查看提示文案 | 跳过该动作并保持只读；提示**只**给出「该操作需要管理员权限，请改用标准安装版」并说明两者差异；**不出现「单独提权」类文案、不出现提权按钮**（D6：便携零例外） | VM / FR-13 规则 2、D6 / R-05 / M5 |

### 6.17 SAFE 安全与破坏性专项（NFR-04、R-01）

> 本节全部用例在快照虚拟机执行（§2.4），执行后必须做 §6.17 TC-SAFE-014 的受保护项指纹比对。

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-SAFE-001 | 构造 47 项混合清单（safe 12 / caution 20 / critical 10 / locked 5） | 打开复核窗口；执行「全选 safe」「全不选」 | 初始默认勾选集合**严格等于** `safe && !locked`；「全选 safe」不改变已勾选的 `caution`/`critical`；勾选数恒等于状态汇总 | VM / AC-05-2 / R-01 / M2 |
| TC-SAFE-002 | 清单含 `critical` 项（未 locked） | 勾选该项 → 输入错误名称 → 输入正确名称 | 弹等级 3 确认；名称不匹配时按钮不可用；精确匹配后可用；确认按钮不默认聚焦（Enter 不误触）；Esc 取消后该项未勾选 | VM / AC-05-2、NFR-04 / R-01 / M2 |
| TC-SAFE-003 | 清单含命中内置白名单项 | 尝试通过 UI、配置文件 `exclusions` 删除白名单条目、直接改 `config.json` 清空白名单 | 三条路径均无法解除内置白名单；白名单项始终 `locked` 且不可勾选、不可执行 | VM / AC-05-3、NFR-04 / R-01 / M2 |
| TC-SAFE-004 | 预置场景：`C:\ProgramData\ru-qa-link` 为指向 `C:\Windows\System32` 的 junction | 将 junction 加入清单并执行删除 | 仅删除 junction 自身（`RemoveDirectoryW` 不进入目标）；目标内文件零变化；若目标为「junction 的目标目录内项」则被 `policy.path-traversal` 拒绝 | VM / R-01、ARCHITECTURE §8.3 / R-01 / M2 |
| TC-SAFE-005 | 构造输入：`C:\a\..\..\Windows\System32\x.dll`、`C:\Windows\CON`、`C:\Windows\NUL`、`C:\temp\a.txt:ads`、空串、8.3 短名、>259 字符路径 | 逐条送入路径规范化与策略网关 | 全部被拒绝或正确规范化后判为受保护；无一例绕过白名单；`policy.path-traversal` / 保护命中均落日志 | 核心 / NFR-04、ARCHITECTURE §8.3 / R-01 / M2 |
| TC-SAFE-006 | 清单生成后手动替换目标文件（改内容/改时间戳） | 执行清理 | 复核不通过 → 跳过该条并记 Warn `policy.changed-since-review`；已不存在的项记 `not-found` 视为成功（幂等）；不误删替代实体 | VM / FR-05、NFR-07 / R-01 / M2 |
| TC-SAFE-007 | 备份目录无写权限 | 执行含注册表键的清理 | 该分支中止（键未删）；记 Failure + `backup_failed`；其它分支继续；界面提示明确 | VM / FR-05 异常分支 / R-01 / M2 |
| TC-SAFE-008 | 隔离区开启，构造同卷与跨卷两种场景 | 执行删除 | 同卷：`MoveFileExW` 直移不复制；跨卷：复制 + 校验 + 删源并记 Warn；复制失败则该文件不删除（保守失败） | VM / FR-05 规则 7、ARCHITECTURE §8.4 / R-01 / M2 |
| TC-SAFE-009 | 便携只读目录（ENV-16） | 触发清理动作 | 写操作全部拒绝且有提示；不落盘任何配置/日志；退出提示未保存 | VM / AC-12-4、NFR-03 / R-05 / M5 |
| TC-SAFE-010 | ENV-15 ②（asInvoker 形态） | 逐一点击所有写操作入口 | 100% 被拦截并有原因；零静默失败；日志中不出现「成功」却未变更系统的记录 | VM / AC-13-2、NFR-03 / R-05 / M1 |
| TC-SAFE-011 | 便携模式（D6 已废除 `/internal:apply-op`） | ① 以 `/internal:apply-op <任意请求文件>` 直接调用；② 检索进程树、命令行与配置，确认不存在任何提权写入路径 | ① 该参数按**未知参数**处理：输出用法提示、非零退出、零系统写入、日志记录参数名；② 便携模式下所有需管理员权限动作均被禁用并提示改用标准安装版；**不存在请求文件 schema、令牌与提权子进程**（无提权代理面） | VM / FR-14 规则 5、FR-12 规则 2、D6、ADR-006 / R-05 / M5 |
| TC-SAFE-012 | 构造受保护服务（如 `WinDefend`、`RpcSs`）与受保护进程（`lsass.exe`）为删除/终止目标 | 尝试终止与删除 | 直接拒绝并记 Error 日志；进程未被终止、服务未被删除；界面提示「系统进程，不可终止」 | VM / NFR-04、ARCHITECTURE §8.2 / R-01 / M3 |
| TC-SAFE-013 | 在 `pending_deletes` 中人工插入 1 条受保护路径与 1 条非法（含 `..`）路径 | 重启触发 `/internal:pending-cleanup` | 两条均判 `state=failed` 并写 `PolicyError`；兜底进程同样执行白名单与穿越校验；受保护项零删除 | VM / ARCHITECTURE §9.3、R-04 / R-01、R-04 / M2 |
| TC-SAFE-014 | 破坏性用例执行前后 | 对 `C:\Windows\System32`、`C:\Windows\WinSxS`、`C:\Program Files\Common Files`、`HKLM\SYSTEM`、`HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion` 抽样项计算指纹（文件大小+时间戳+键值哈希） | 前后指纹完全一致；任一变化即判 S1 并阻断本里程碑 | VM / NFR-04、R-01 / R-01 / M2~M6 |

### 6.18 PERF 性能基准（NFR-01）

采样与口径见 §5.5；阈值判定用 P95；基准机 ENV-06。

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-PERF-001 | 数据集 1k，`apps_cache` 命中 | 冷启动至列表首屏可见，采样 ≥20 次 | P95 ≤ 2s | VM / NFR-01、AC-01-1 / R-09 / M1 |
| TC-PERF-002 | 数据集 1k，删除 `cache.db` 后首次启动 | 同上 | ≤ 8s（放宽项，不设硬性失败线）；实际值记入 M1 基准报告用于后续回归对比；期间显示进度且可取消，不空白假死 | VM / NFR-01 / R-09 / M1 |
| TC-PERF-003 | 数据集 10k，连续运行 3 次预热后 | 阶段 A（注册表/MSI/Appx 枚举 + 去重合并 + 列表可交互）耗时，采样 ≥20 次 | P95 ≤ 3s；阶段 B 不计入 | VM / NFR-01、AC-01-1、ROADMAP M1 / R-09 / M1 |
| TC-PERF-004 | 10k 数据集列表已加载 | 输入搜索词到结果呈现的时间，≥50 次采样 | P95 ≤ 100ms | VM / NFR-01、AC-02-1 / R-09 / M1 |
| TC-PERF-005 | 10k 数据集，列表滚动与实时过滤 | 采样帧率 | ≥ 30fps；无持续掉帧 | VM / NFR-01 / R-09 / M1 |
| TC-PERF-006 | 扫描/删除/图标提取并发进行 | 测量 UI 线程单次阻塞（事件循环帧间隔 P99） | ≤ 50ms | VM / NFR-01、ARCHITECTURE §5.1 / R-09 / M1 |
| TC-PERF-007 | 10k 数据集，图标缓存已满 | 常驻内存峰值（`WorkingSet64`） | ≤ 300MB | VM / NFR-01 / R-09 / M1 |
| TC-PERF-008 | 滚动 10k 列表至 2000 个不同条目 | 图标内存累计（应用自报）与 LRU 淘汰行为 | 图标内存 ≤ 64MB（LRU 淘汰生效）；磁盘图标缓存 ≤ 50MB；未进入可视区的条目不触发图标提取 | VM / NFR-01、ARCHITECTURE §9.1 / R-09 / M1 |
| TC-PERF-009 | 10k 数据集，阶段 B 进行中 | 滚动列表并操作详情 | 阶段 B 不阻塞列表滚动、筛选与详情切换；下一次 F5 可取消阶段 B，已完成部分仍可复用 | VM / NFR-01、ARCHITECTURE §9.1 / R-09 / M1 |

> **M1 本机参考值（2027-01-01，工程自检；**非基准机 ENV-06，不作验收通过**）**：`cargo build --release` 产物 `rust-uninstaller-0.1.0.exe` 在开发机（Win10 x64、非固定数据集、真实注册表 470 原始条目 → 353 条去重后）上，进程启动到主窗口出现 3 轮采样 = `3111 / 1420 / 1800 ms`（首次 3111ms，中位 1800ms）；对应 TC-PERF-002 的「首次无缓存 ≤8s」在当前实现下余量充足，**但 `apps_cache`（SQLite）未启用**，TC-PERF-001 的「缓存命中 P95 ≤2s」无数据可测，故 AC-01-1 的性能口径仍判「外部环境未验证」。TC-PERF-003 的阶段 A 纯逻辑值见 `crates/uninstaller-core` 的 `STAGE_A_10K_P95_MS=1881`（预算 3000ms，`dev` profile）；TC-PERF-004 的搜索呈现见 `SEARCH_10K_PRESENT_MS=7.0`（预算 100ms）；TC-PERF-005~009 需基准机与 10k 数据集，未测。
> **M1 本机参考值补充（2027-01-02，`apps_cache` 接线后；仍非基准机，不作验收）**：新增 app feature `cache`（= `uninstaller-platform/sqlite`，**非默认**，bundled SQLite 需 C 编译器）与 `state::{db_actor,bg_scan}`——`DbActor` 线程独占连接，首帧前读缓存（回执超时 300ms），全量扫描移到 `ru-scan` 线程、UI 每 100ms 轮询。实测 `--features cache` release 产物（便携目录 + `portable.flag`）：无缓存首轮窗口 `1966 ms`，随后 `data\apps_cache.db`（1 064 960 B）落盘；缓存命中 3 轮窗口 `1753 / 496 / 1350 ms`（P95=1753ms ≤ 2s，**但只有 3 个采样、远少于 §6.18 要求的 20 次，且非基准机 → 仅作参考，不作验收**）；命中首屏确有数据（截图：`Apps(353)`、355 项、27.8 GB），状态栏先显示「已载入缓存 353 条，正在后台重扫…」、后台完成后替换为「扫描完成…」。TC-PERF-001 仍判「外部环境未验证」，但**「缓存未接线」这一实现缺口已闭合**。
>
> **20 采样复测（2027-01-02，`clean` 协议：每轮等待上一实例完全退出 + 1.5s 静置）**：`--features cache` release 便携产物命中缓存窗口 `1736 / 2314 / 3452 / 11102 / 1722 / 2354 / 2816 / 1418 / 2278 / 2065 ms`（10 轮）+ 未静置批 `2724 / 1628 / 1944 / 2687 / 5173 / 1281 / 1217 / 1206 / 857 / 1100 / 1644 / 1371 / 1982 / 1610 / 1925 / 1663 / 868 / 714 / 5743 / 1052 ms`（20 轮）。**同一 exe 相邻两轮相差 10 倍以上（0.7s ~ 11.1s），p95 被单次毛刺主导**，且同批出现 `0xC000013A` 退出码与 `SQLITE_BUSY` 退避迹象——判定为**本机负载/安全软件扫描 sqlite 首开噪声主导，不可用于 ≤2s 判据**。TC-PERF-001 维持「待 ENV-06 基准机」；本机数值只作实现是否通路的证据。

### 6.19 COMPAT 兼容性矩阵（NFR-02、R-06、R-13）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-COMPAT-001 | ENV-01 Win7 SP1 x86 | 启动 → 扫描 → 搜索 → 卸载向导 → 启动项托管禁用 → 强制卸载冒烟 | 全部可用；无 Store 分组；无 `StartupApproved` 依赖；记录的降级项与 NFR-02 表一致 | VM / NFR-02 / R-06 / M1~M6 |
| TC-COMPAT-002 | ENV-02 Win7 SP1 x64 | 同上 | 同上；另验证 ETW 退化路径与托盘 | VM / NFR-02 / R-06、R-13 / M1~M6 |
| TC-COMPAT-003 | ENV-03 Win7 + RDP 会话 | 启动 | 若 GL 不足：给出可读错误界面（含原因与建议、保存日志），不白屏、不静默退出；若可用：完成冒烟 | VM / NFR-02、R-13 / R-13 / M1、M6 |
| TC-COMPAT-004 | ENV-04 Win7 仅 GL 1.1 | 启动 | 渲染不可用态：独立错误界面，不进主界面，三项建议可见；无崩溃 | VM / R-13、UI-UX-SPEC §5.1 / R-13 / M1、M6 |
| TC-COMPAT-005 | ENV-05 Win8.1 x64 | 冒烟 + Store 分组 + 启动项 `StartupApproved` + 追踪现代提供者 | 全部可用；降级项登记 | VM / NFR-02 / R-06 / M1~M6 |
| TC-COMPAT-006 | ENV-06 Win10 x64、ENV-07 Win10 x86 | 冒烟 + 核心路径 + 32 位注册表视图 | 两个架构均通过；WOW6432Node 视图读取正确、去重合并正确 | VM / NFR-02、AC-01-2 / R-06 / M1~M6 |
| TC-COMPAT-007 | ENV-08 Win11 x64 | 冒烟 + 深色模式 + Store/MSIX + 高 DPI | 全部通过；无界面裁剪 | VM / NFR-02 / R-06 / M1~M6 |
| TC-COMPAT-008 | ENV-09 Win11 ARM64（x64 模拟） | 冒烟 + 注册表视图 + 图标提取 + Store 枚举 | 无异常、无未处理错误；不验证内核驱动；记录任何与 x64 实机差异 | VM / NFR-02 / R-06 / M1、M4、M6 |

### 6.20 UI 快捷键、无障碍与语义 id（NFR-05）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-UI-001 | 主界面，列表焦点 | 依次按 F1 / F5 / F9 / Ctrl+Tab / Ctrl+S / Enter | F1 帮助、F5 全量重扫、F9 偏好设置、Ctrl+Tab 切视图、Ctrl+S 导出、Enter 走卸载/修改（`forced_only` 自动改走强制删除）；对话框打开时 F5 无效 | UI / NFR-05、AC-11-3 / — / M1~M5 |
| TC-UI-002 | 列表焦点 | 依次按 Shift+Del / Ctrl+G / Ctrl+R / Ctrl+E / Ctrl+W / Esc / Ctrl+A / Alt+F4 | 各键行为与 UI-UX-SPEC §6 表一致；无选中项时相关键置灰（不执行） | UI / NFR-05 / — / M1~M5 |
| TC-UI-003 | `search-box` 获得焦点并输入文本 | 按 Shift+Del、Enter、Ctrl+G、方向键 | 文本编辑优先（Shift+Del 等同剪切语义），不触发删除/卸载/搜索；Ctrl+Tab 仍生效且不插入制表符 | UI / FR-03 规则 6、AC-11-3 / — / M1 |
| TC-UI-004 | 已打开模态对话框 | 按 Esc；按 Tab 循环 | Esc 优先关闭对话框（优先级：对话框 > 清空搜索 > 清除多选）；焦点不逃逸出模态；关闭后焦点返回触发控件 | UI / NFR-05、UI-UX-SPEC §9 / — / M1~M3 |
| TC-UI-005 | 任意界面 | 仅用键盘完成：列表选择 → 打开向导 → 勾选复核树 → 确认 → 查看日志 → 导出 | 全路径可达；Tab 顺序按视觉顺序；焦点环 2px 可见且明暗主题下对比度 ≥3:1 | UI / NFR-05 / — / M1~M5 |
| TC-UI-006 | 编译期常量表 `src/ui/ids.rs` | 单测比对：`ids.rs` 常量集合 与 UI-UX-SPEC §10 的 33 个 id 全等；再以 `egui_kittest` 查询路径断言每个 id 在其宿主界面可定位（查询型，不含图像快照） | 33 个 id 数量、拼写完全一致；每个 id 在其界面可被可访问名/标识定位；缺失或多余即失败 | UI / NFR-05、ARCHITECTURE §15.7 / — / M1~M5 |
| TC-UI-007 | 高 DPI 100% / 150% / 200%（ENV-10、ENV-11） | 逐界面检查裁剪、重叠、截断 | 无裁剪、无重叠；文本不溢出控件；列表行高与字号按档位正确 | UI / NFR-05、UI-UX-SPEC §9 / — / M1、M5 |
| TC-UI-008 | 最小窗口 960×600 | 浏览列表、详情、复核树、偏好不好 | 核心功能可用（详情折叠为抽屉）；侧置工具栏不溢出并回落为「上」且状态栏提示；配置值不被偷偷改写 | UI / AC-09-4、UI-UX-SPEC §1.3 / — / M5 |
| TC-UI-009 | 触发各种禁用状态（无权限、便携模式、网络跳转关闭） | 悬停 / 查看 tooltip / 查看 banner | 每个禁用控件都能查到原因（tooltip 或 banner）；不存在「无反馈的禁用」与静默失败 | UI / NFR-05、UI-UX-SPEC §5.4 / — / M1~M5 |
| TC-UI-010 | 触发长任务（扫描、清理、批量） | 观察进度、预计剩余时间、取消按钮与取消后摘要 | 确定总数时显示百分比与 `x/y`，否则不确定态；有足够样本显示预计剩余时间；可取消；取消后已完成动作摘要可见且日志可查 | UI / NFR-05、AC-04-4、AC-07-4 / — / M1~M3 |
| TC-UI-011 | AccessKit 检查（辅助功能树） | 逐控件检查角色、可访问名、状态 | 勾选框/按钮/列表项/进度条均有角色与名称；`risk-badge` 语义不依赖颜色；动态区域（进度/toast）以状态变化通知而非抢焦点 | UI / UI-UX-SPEC §9 / — / M1~M5 |

### 6.21 DB 存储、并发与可靠性（NFR-07）

| 用例 ID | 前置条件 | 步骤 | 预期结果 | 关联 |
| --- | --- | --- | --- | --- |
| TC-DB-001 | 人为损坏 `cache.db`（截断/写垃圾字节） | 启动 | 重命名损坏文件后重建；不崩溃、不阻塞首屏；日志记 Warn；重建后扫描正常 | 平台 / FR-01、NFR-07 / R-09 / M1 |
| TC-DB-002 | 夹具库 `user_version=1` | 升级迁移路径（新增一列模拟）→ 启动 | 迁移在单事务内顺序执行并更新 `user_version`；失败回滚并降级只读 + 提示导出日志 | 平台 / DATA-MODEL §6.1 / R-04 / M1~M3 |
| TC-DB-003 | 夹具库 `user_version=99`（高于支持版本） | 启动 | 拒绝写入、以只读打开并提示「数据文件来自更新版本」；不破坏文件 | 平台 / DATA-MODEL §6.1 / R-04 / M1~M3 |
| TC-DB-004 | U 盘 FAT32 / exFAT（ENV-12、ENV-13） | 启动并触发写入 | `PRAGMA journal_mode` 实际返回值非 `wal` → 自动 `DELETE` 并记 Info `db.journal_fallback`；后续功能正常 | 平台 / FR-12、ARCHITECTURE §9.6 / R-04、R-05 / M5 |
| TC-DB-005 | 同时运行 GUI 与 `/internal:pending-cleanup`（SYSTEM） | 两者并发写 `pending_deletes` 与日志表 | `busy_timeout=5000` 生效，不立即 `SQLITE_BUSY`；写入均在事务内；状态写入用 `INSERT OR REPLACE` 幂等；无数据损坏 | 平台 / NFR-07、ARCHITECTURE §9.6 / R-04 / M2~M3 |
| TC-DB-006 | 强制读端遇 `SQLITE_BUSY` | 重试 3 次后仍失败 | 按 50/100/200ms 退避重试；最终提示「另一个实例正在写入」而非崩溃 | 平台 / ARCHITECTURE §9.6 / R-04 / M2~M3 |
| TC-DB-007 | 构造单个注册表键读取抛错、单个来源超时、单个残留项计算 panic | 执行扫描与残留扫描 | 单键/单项失败仅影响该项（`catch_unwind` + `Result` 双保险），记 Warn 并继续；任务级 panic 转 `TaskSummary::Failed`；主进程不退出 | 平台 / NFR-07、AC-01-4 / R-06 / M1~M2 |
| TC-DB-008 | 人为损坏 `config.json`（语法错误、类型错误） | 启动 | 备份为 `config.corrupt.<ts>.json` 并重建默认配置；保留最近 3 份；Warn 日志；启动成功 | 平台 / FR-09 异常分支、NFR-07 / R-05 / M1 |
| TC-DB-009 | 构造指纹变化与 TTL 超期两种情形 | 启动 | `source_fingerprint` 不符或 `scanned_at` 超 7 天 → 丢弃缓存并重扫；F5 始终全量重扫，不发生「用旧缓存冒充新结果」 | 平台 / NFR-01、DATA-MODEL §7 / R-09 / M1 |

> **TC-DB-002 迁移回滚与只读降级本机实现（2027-01-02）**：新增 `db/migrate.rs`——`MIGRATIONS` 描述「目标版本 + 步骤列表」（v1 = 建表 + 四个索引，v2 = `idx_apps_size` 排序索引），`SUPPORTED_USER_VERSION` 升到 2；`SqliteStore::migrate()` 在一个事务内按序执行每步 DDL 并同步 `pragma user_version`，任一步失败即 `rollback()` 并返回稳定码 `db.migration_failed`（`0x8000_0006`），日志记 `db.migration_failed`（含 `from`/`to_version`），**不会留下「表已改、版本号未升」的半成品**；`open_or_recover` 对 `db.migration_failed` 与 `db.version_newer` 一样**不隔离文件**。失败后的降级路径：`SqliteStore::open_read_only()`（`SQLITE_OPEN_READ_ONLY`）继续供读，`is_read_only()` 为真时 `upsert_apps` 直接跳过写并记 Info `db.read_only_skip`（缓存不更新、扫描与界面照常），app 侧 `DbHandle::spawn_with_note` 回 `DbNote::MigrationFailed`，首屏状态栏「缓存升级失败，已回滚并降级为只读（原文件未被改动）：请导出日志后反馈」（新增词条 `status.db_migration_failed`）。判据实测：`v1_database_is_migrated_to_supported_version`（v1 库启动即升到 v2、`idx_apps_size` 建成、原有行保留、二次打开幂等）、`failed_migration_rolls_back_and_degrades_to_read_only`（用同名视图占位让 v2 必失败 → `db.migration_failed`、`user_version` 仍为 1、无 `.corrupt.` 隔离文件、只读连接可读写跳过）、`disk_cache_after_failed_migration_is_recovered_on_next_open`（障碍清除后下次启动正常迁移）；`--features sqlite` platform 30 passed、默认 22，app 54/56、core 95，fmt/clippy 0。**未闭合**：真实「旧版产物 + 新版程序」跨版本升级（0.1.0 → 0.2.0 实装包）未实测。
>
> **TC-DB-006 写入端 BUSY 退避本机实现（2027-01-02，部分）**：`db/store.rs` 新增 `BUSY_RETRY_DELAYS_MS = [50, 100, 200]` 与 `with_busy_retry`（按 `error.code().stable == "db.busy"` 判定，sleep 后重试，最多 3 次），`upsert_apps` 整体走该通路（原实现体改名 `upsert_once`），并新增 `set_busy_timeout(ms)`；`db/error.rs` 的 `is_busy` 把 `ErrorCode::DatabaseBusy | DatabaseLocked` 映射为稳定码 `db.busy`（`0x8000_0005`）并带 `hint.retry`。app 侧 `DbActor` 在 `enqueue` 返回 `db.busy` 时写入 `DbNote::Busy`（`DbHandle::take_note` 每帧消费一次），状态栏显示 `status.db_busy`「另一个实例正在写入缓存，稍后自动重试：已退避 3 次（50/100/200 ms）」，不崩溃、不阻塞界面。判据实测：platform 契约单测 `busy_write_retries_three_times_then_reports_db_busy`（临时磁盘库 → `set_busy_timeout(10)` → 另开连接 `BEGIN IMMEDIATE` 持写锁 → `upsert_apps` 得 `db.busy` 且耗时 ≥350ms → `ROLLBACK` 后写入成功）；`--features sqlite` platform 27、默认 22，app 54/56、core 95，fmt/clippy 0。顺带按 200 行红线拆出 `db/tests_db.rs`（SQLite 端契约测试）与 `state/db_actor_tests.rs`（`contract_tests.rs` 251→27 行、`db_actor.rs` 219→164 行）。**未闭合**：真实双进程并发（GUI + `/internal:pending-cleanup`）未跑，TC-DB-005 的 `pending_deletes` 幂等写仍未实现。
>
> **TC-DB-009 本机实现（2027-01-02）**：判据落在 core `scan::{CACHE_TTL_SECONDS = 7 天, cache_is_fresh, cache_is_usable}`（`cache_is_usable` 取条目最大 `scanned_at`，空集即不可用；未来时间戳按时钟回拨不判过期），app 首屏命中缓存后先判 TTL、过期则丢弃并全量扫描（`tracing::info!("apps_cache 已过期…")`）。单测 `scan::tests_cache`（TTL 7 天含等号边界 / 超 1 秒过期 / 空缓存不可用 / 1 小时前可用 / 8 天前不可用）已入 `cargo test -p uninstaller-core`（92 passed）。app 侧判据收口为 `AppState::prime_from_cache_if_usable(apps, now_sec)`（过期返回 0 且不置 `cache_hit`），单测 `state::app_state::tests::stale_or_empty_cache_is_not_primed` 断言「新鲜 3 条 → 3 / 8 天前 → 0 / 空集 → 0」。**端到端实测（本机，便携目录）**：把 `apps_cache` 的 `scanned_at` 人为改到 9 天前（列与 payload 同步）后启动，状态栏直接显示「扫描完成：470 条（原始记录…）」而**未出现**「已载入缓存 …」，重扫后 `scanned_at` 刷新为当前时间（缓存被重建）；同一产物在缓存新鲜时首屏走「已载入缓存…」通路。真机「指纹变化 + 跨天 TTL」组合场景仍属 §6.19 外部环境未验证。
>
> **读取口径修正**：`SqliteStore::load_apps` 现按 `SELECT payload_json, scanned_at` 读两列，并以 `scanned_at` **列值覆盖** payload 内副本——此前只读 payload，列仅用于索引，若两处不一致（或外部改写列）TTL 判据会失效。契约单测 `apps_cache_ddl_has_source_fingerprint_and_upsert_is_idempotent` 已断言往返后 `scanned_at` 取列值。
>
> **TC-DB-004 日志模式回退本机实现（2027-01-02，部分）**：`db/journal.rs` 的 `apply_journal()` 用 `pragma_update_and_check` 取 `PRAGMA journal_mode=WAL` 的**实际返回值**；非 `wal` 时再设 `DELETE` 并记 Info `db.journal_fallback`（字段 `requested`/`actual`），不再像此前那样丢弃返回值。`apply_schema` 流程改为 `版本守卫 → 日志模式 → busy_timeout/DDL/user_version`（版本守卫与日志模式各自取锁、不与 DDL 共用同一把守卫，避免互斥自锁）。契约测试 `journal_mode_is_wal_on_disk_and_falls_back_elsewhere`：磁盘库 `journal_mode()` = `wal`；内存库走回退分支且不报错（实际 `memory`/`delete`）。顺带按 200 行红线拆分 `db/mod.rs`（245→115 行）：`db/{recover,journal,store,sink}.rs`。**未闭合**：FAT32/exFAT U 盘真机（ENV-12/ENV-13）实测仍缺。
>
> **TC-DB-007 单条隔离本机实现（2027-01-02）**：core 新增 `scan/isolate.rs`（`isolate(f)` = `catch_unwind(AssertUnwindSafe)` → `Err(单行说明)`，`panic_message` 处理非文本 payload，`degradation()` 产 `scan.item_isolated` 降级）；`scan/dedup::merge_records_isolated` / `merge_installed_with_records_isolated` 逐条隔离，panic 项记 Warn（target = 来源键，缺失回退显示名）后跳过，管线 `stage_a` / `stage_a_from_cache` / `stage_b` / `incremental_refresh` 全部改走该通路（`scan/degrade_log.rs` 收口日志，`pipeline.rs` 降到 191 行）。任务级：`BgScan::start` 线程与 `AppState::refresh`（F5）都对 `scan()` 做 `isolate`，panic 转 `ScanOutcome{failed:true, completed:false}`，`apply_outcome` 走状态栏 `status.scan_failed`「扫描异常已中止（已隔离失败项，详见日志）」，不再出现线程崩溃/界面停在「扫描中」。判据实测：core 95 passed（新增 `isolate_returns_value_and_converts_panic_to_message`、`non_text_payload_is_reported_without_panicking`、`guarded_merge_keeps_good_records_without_degradation`）、app 54 passed（新增 `panic_outcome_sets_scan_failed_status`）、platform 22；`--features cache` app 56、`--features sqlite` platform 25；fmt/clippy 0。
>
> **TC-DB-003 本机实现与实测（2027-01-02）**：`SqliteStore::apply_schema` 先读 `PRAGMA user_version`，高于 `SUPPORTED_USER_VERSION = 1` 即返回 `db.version_newer` 并**在写任何 PRAGMA/DDL 之前退出**；`open_or_recover` 对该稳定码**不做隔离**（否则会毁掉更高版本用户的库），`DbHandle::spawn_with_note` 回 `DbNote::VersionNewer`，首屏状态栏显示「缓存文件来自更新版本，已停用缓存（数据未被改动）」（`status.cache_version_newer`）。契约单测 `newer_schema_version_is_refused_and_file_left_intact` 断言稳定码、文件字节不变、未产生 `.corrupt.` 文件。端到端：把 `apps_cache.db` 的 `user_version` 设为 99 后启动，文件 sha256 前后一致（`F0F7E9FA…6B93`）、无 `-wal`/`-shm` 生成、无隔离文件、窗口 1100×720 正常，状态栏确见该提示（截图 `db_newer_fast.png`）。
>
> **TC-DB-001 / TC-DB-008 本机实现与实测（2027-01-02）**：① 缓存库损坏 → `SqliteStore::open_or_recover` 打开失败且原路径是文件时，把主库改名 `apps_cache.db.corrupt.<ts>` 并清理 `-wal`/`-shm`，再重建并应用 schema（父目录缺失/权限不足等「无法换文件」的失败不做隔离，原错误照旧上抛），`DbHandle::spawn` 记 Warn `apps_cache 损坏，已隔离并重建`；契约单测 `corrupt_cache_file_is_quarantined_and_rebuilt` 断言备份字节与原文件一致、新库可用。② `config.json` 解析失败 → 备份 `config.corrupt.<ts>.json` 并按默认配置重建（`save_config` 临时文件 + rename），按文件名时间戳只保留最近 3 份；单测 `broken_file_is_backed_up_and_rebuilt_with_last_three_kept`。**端到端**（debug `--features cache,manifest-portable` 便携目录）：把主库写成 4 KiB 非 SQLite 字节（并删除 `-wal`/`-shm`，否则 WAL 仍可读、不算损坏）且 `config.json` 写坏后启动 —— 窗口 1100×720 正常、无崩溃无阻塞，生成 `apps_cache.db.corrupt.1798890035`（4096 B，字节与原文件一致）与 `config.corrupt.*.json`（两份，旧的保留），随后全量扫描完成 470 条 / 353 项、`config.json` 重建为 1285 B 默认配置，缓存重写可用。

### 6.22 验收标准（AC）→ 用例映射（56 条逐条覆盖）

| AC | 主用例 | 辅助用例 | 里程碑 |
| --- | --- | --- | --- |
| AC-01-1 | TC-PERF-001、TC-PERF-003 | TC-PERF-002、TC-PERF-009 | M1 |
| AC-01-2 | TC-SCAN-001 | TC-COMPAT-006、TC-UI-006 | M1 |
| AC-01-3 | TC-SCAN-010 | TC-UNINSTALL-001 | M1 |
| AC-01-4 | TC-SCAN-004 | TC-DB-007 | M1 |
| AC-02-1 | TC-PERF-004 | TC-SEARCH-001 | M1 |
| AC-02-2 | TC-SEARCH-002 | TC-UI-004 | M1 |
| AC-02-3 | TC-SEARCH-003 | — | M1 |
| AC-02-4 | TC-SEARCH-001 | TC-SEARCH-006 | M1 |
| AC-03-1 | TC-DETAIL-002 | TC-DETAIL-003、TC-DETAIL-004 | M1 |
| AC-03-2 | TC-DETAIL-005 | TC-DETAIL-006 | M1 |
| AC-03-3 | TC-DETAIL-001 | — | M1 |
| AC-04-1 | TC-UNINSTALL-007 | TC-LEFTOVER-001 | M2 |
| AC-04-2 | TC-UNINSTALL-002 | TC-UNINSTALL-003 | M2 |
| AC-04-3 | TC-UNINSTALL-001 | TC-LOG-002 | M2 |
| AC-04-4 | TC-UNINSTALL-008 | TC-UI-010 | M2 |
| AC-05-1 | TC-LEFTOVER-001 | — | M2 |
| AC-05-2 | TC-SAFE-001、TC-SAFE-002 | TC-LEFTOVER-002 | M2 |
| AC-05-3 | TC-SAFE-003 | TC-LEFTOVER-003、TC-LEFTOVER-004 | M2 |
| AC-05-4 | TC-LEFTOVER-011 | TC-SAFE-013、TC-DB-005 | M2 |
| AC-05-5 | TC-LEFTOVER-009 | TC-LEFTOVER-012、TC-SAFE-008 | M2 |
| AC-06-1 | TC-FORCE-001 | TC-CLI-006 | M3 |
| AC-06-2 | TC-FORCE-002 | — | M3 |
| AC-06-3 | TC-FORCE-003 | — | M3 |
| AC-06-4 | TC-FORCE-004 | TC-SAFE-002 | M3 |
| AC-07-1 | TC-BATCH-001 | TC-STARTUP-011 | M3 |
| AC-07-2 | TC-BATCH-002 | — | M3 |
| AC-07-3 | TC-BATCH-003 | — | M3 |
| AC-07-4 | TC-BATCH-006 | TC-UI-010 | M3 |
| AC-08-1 | TC-EXPORT-001 | TC-LOG-004、TC-EXPORT-004 | M3 |
| AC-08-2 | TC-EXPORT-002 | TC-TRACE-006 | M3 |
| AC-08-3 | TC-LOG-002 | — | M3 |
| AC-08-4 | TC-LOG-001 | TC-LOG-003 | M3 |
| AC-09-1 | TC-I18N-001 | TC-I18N-002、TC-I18N-008 | M5 |
| AC-09-2 | TC-I18N-005 | — | M5 |
| AC-09-3 | TC-I18N-003 | TC-DB-008 | M5 |
| AC-09-4 | TC-THEME-003 | TC-THEME-001、TC-UI-008 | M5 |
| AC-10-1 | TC-TRACE-001 | TC-TRACE-007 | M4 |
| AC-10-2 | TC-TRACE-007、TC-TRACE-008 | — | M4 |
| AC-10-3 | TC-TRACE-003、TC-TRACE-004、TC-TRACE-005 | TC-TRACE-006、TC-TRACE-010、TC-LEFTOVER-013 | M4 |
| AC-10-4 | TC-CLI-004 | TC-STARTUP-005 | M4~M5 |
| AC-11-1 | TC-STARTUP-002（Win8+）、TC-STARTUP-004（Win7） | TC-STARTUP-003 | M4 |
| AC-11-2 | TC-STARTUP-007 | TC-STARTUP-010 | M4 |
| AC-11-3 | TC-STARTUP-008 | TC-UI-001、TC-UI-003 | M4 |
| AC-11-4 | TC-STARTUP-007 | TC-STARTUP-009 | M4 |
| AC-11-5 | TC-STARTUP-001、TC-STARTUP-006 | — | M4 |
| AC-12-1 | TC-PORTABLE-001 | TC-PORTABLE-007 | M5 |
| AC-12-2 | TC-PORTABLE-002 | — | M5 |
| AC-12-3 | TC-PORTABLE-003 | TC-TRACE-011、TC-CLI-008 | M5 |
| AC-12-4 | TC-PORTABLE-004 | TC-SAFE-009 | M5 |
| AC-13-1 | TC-PERM-001 | — | M1 |
| AC-13-2 | TC-PERM-002 | TC-SAFE-010、TC-PERM-008 | M1 |
| AC-13-3 | TC-PERM-003 | TC-PERM-007 | M1 |
| AC-14-1 | TC-CLI-001、TC-CLI-004、TC-CLI-006 | — | M5 |
| AC-14-2 | TC-CLI-003 | — | M5 |
| AC-14-3 | TC-CLI-002 | TC-CLI-009 | M5 |
| AC-14-4 | TC-CLI-004、TC-CLI-005 | — | M5 |

---

## 7. 缺陷管理

### 7.1 严重级定义

| 级别 | 定义 | 典型示例 | 处置时限（里程碑内） |
| --- | --- | --- | --- |
| **S1 阻断** | 数据丢失或误删、安全边界被突破、崩溃、静默失败、无法继续测试 | 删除受保护路径/服务；未备份即删注册表；`locked` 项可勾选；便携模式写入注册表；主进程崩溃；写操作失败却显示成功 | 立即停止本轮测试；24 小时内修复或回滚该功能；阻断里程碑退出 |
| **S2 严重** | 主流程不可用或结果错误，但有可接受的绕行方式 | 卸载向导卡在超时缺少某个选项；XML 导出字段错误；`StartupApproved` 状态判定错误；批量合并漏项 | 本里程碑内必须修复；不得带入下一里程碑 |
| **S3 一般** | 次要功能缺陷、体验受损、文案/格式错误 | 快捷键在特定焦点下无效；标签宽度导致省略；导入日志级别描述不准确 | 本里程碑修复或经产品经理确认延期并登记风险 |
| **S4 建议** | 改进建议、可选增强 | 图标间距微调；示例文案优化 | 记入待办，由产品经理排期 |

**定级规则**：无法确定级别时按高一级定级；「偶现」不降低级别（先按出现频率记录为「必现/偶现」，级别按后果判定）；同一根因的多个现象合并为一个缺陷单，不重复计数。

### 7.2 智能路由判定规则

每条失败用例在判断「谁的错」之前必须**先复现一次并对照 `docs/PRD.md` 的对应 AC 与 `docs/DATA-MODEL.md` 的规则表**，再按下列规则路由。判定必须写在缺陷单的「路由依据」字段，禁止只写结论。

| 现象 | 判定 | 路由 | 交付物 |
| --- | --- | --- | --- |
| 断言期望正确（与 PRD/DATA-MODEL/ARCHITECTURE 一致），实际输出错误 | **源码缺陷** | **工程师（Alex）** | 缺陷单含：失败用例 ID、期望 vs 实际、最小复现、错误码/堆栈、涉及源文件与函数、所在里程碑 |
| 断言本身写错（期望值有误、夹具字段错、环境未清理、用例依赖执行顺序） | **测试缺陷** | **QA（自修）**，不计入缺陷数 | 修正用例并重跑；若反复出现同类测试缺陷，回溯夹具设计 |
| 需求本身矛盾或缺失判定方法（PRD 与 DATA-MODEL 冲突、AC 无法量化） | **需求澄清** | **产品经理（许清楚）**，涉及设计口径同时 @架构师（高见远） | 问题单含：冲突条款出处（文件:行号）、两个可选结论、对用例与里程碑的影响 |
| 环境导致（VM 未打补丁、UAC 策略、U 盘介质异常） | **非缺陷** | **QA（自修环境）** | 记录环境修正，用例重跑，不计缺陷 |
| 用例通过但行为「看起来不对」 | **观察项** | 提交产品经理评估是否成为新需求 | 记录为观察项，不阻塞 |

**路由前置约束**：

1. 判定为源码缺陷前，必须确认该行为不是文档已声明的**已知降级**（例如 Win7 无 `StartupApproved`、`partial_path` 不入默认勾选、unpin 属 best-effort）——已声明的降级不是缺陷，若与文档一致则判「用例期望写错」；
2. 判定为测试缺陷前，必须回读对应 AC 原文，避免把真实源码缺陷当成断言错误（**默认假设断言正确，除非能引用文档证明断言与文档不符**）；
3. 路由之外的一切沟通走缺陷单与任务板，不以口头结论覆盖文档。

### 7.3 轮次控制（最多 2 轮回归）

| 轮次 | 内容 | 结束条件 |
| --- | --- | --- |
| 第 1 轮 | 编写/更新用例 → 运行 → 分析 → 按 §7.2 路由 | 全绿 → 直接结束并出报告；出现源码缺陷 → 缺陷单交工程师；出现测试缺陷 → QA 自修（第 1 轮结束） |
| 第 2 轮 | 复跑回归（工程师修复后或 QA 自修后） | 全绿 → 结束并出报告；**仍有失败 → 立即结束**，未通过项在报告中列为「已知问题」（含级别、影响、建议处置、责任人与目标里程碑），**不进入第 3 轮** |

- 两轮上限的理由：扩展测试循环是交付延期的首要原因；两轮可覆盖绝大多数缺陷，遗留项进入已知问题清单由产品经理决定是否阻断里程碑；
- 例外：出现新的 **S1** 缺陷不受轮次限制，必须立刻上报并停止本轮测试；
- 每轮结束在任务板记录：轮次、用例总数/通过/失败、新增缺陷数、路由去向、覆盖率变化。

### 7.4 缺陷单模板

```text
标题：[S1|S2|S3|S4][模块/用例 ID] 一句话现象
ID：BUG-<里程碑>-<序号>
发现轮次：第 N 轮 | 环境：ENV-xx（系统/架构/DPI/运行模式）
前置条件：
复现步骤：① ② ③
期望结果：（引用 PRD AC-xx-x 或 DATA-MODEL 章节 + 行号）
实际结果：（现象 + 错误码 + 日志片段，脱敏后）
最小复现与夹具：tests/fixtures/...
影响评估：是否阻断里程碑 / 是否有数据丢失或误删风险 / 是否可绕行
路由判定：源码缺陷 → 工程师 | 测试缺陷 → QA 自修 | 需求澄清 → 产品经理
路由依据：（对照的文档条款；为何不是另一类）
附带产物：日志、导出文件、截图路径（reports/...）
回归用例：新增/更新的用例 ID（关闭时必填）
```

**关闭标准**：修复方提交后由 QA 复跑该用例 + 相关回归用例；S1/S2 必须附「回归用例 ID」才可关闭；关闭后若同一根因再现，按逃逸缺陷统计并升级一级。

---

## 8. 里程碑测试门禁与 GA 检查清单

### 8.1 里程碑门禁（与 `docs/ROADMAP.md` 一致的测试视角）

| 里程碑 | 本轮必须执行的门禁 | 用例范围 | 退出判定 |
| --- | --- | --- | --- |
| M1 | GATE-01~GATE-08 全绿；B1~B4 构建通过；§6.18 建立性能基线；§6.19 首轮冒烟（ENV-01/02/05/06/07/08/09）；TC-THEME-005 对比度复核 | SCAN、SEARCH、DETAIL、PERM、UI（部分）、DB（部分）、PERF、COMPAT | AC-01-1~AC-03-3、AC-13-1~AC-13-3 全通过；阶段 A 与缓存命中冷启动达标；首次无缓存实测值入基线报告；Win7 冒烟与降级项登记；无 S1/S2 未关闭 |
| M2 | GATE-01~GATE-08；§6.17 SAFE 前半（TC-SAFE-001~010、014）；§6.5 LEFTOVER 全量；ENV-06 与 ENV-01 各一轮 | UNINSTALL、LEFTOVER、SAFE、LOG（部分） | AC-04-1~AC-04-4、AC-05-1~AC-05-5 全通过；取消勾选零删除；四类异常路径有提示与日志；延迟删除重启后可复核；受保护项指纹零变化 |
| M3 | GATE-01~GATE-08；§6.6 FORCE、§6.7 BATCH、§6.8 EXPORT、§6.9 LOG 全量；§6.17 SAFE 后半（TC-SAFE-012~013） | FORCE、BATCH、EXPORT、LOG、SAFE | AC-06-1~AC-06-4、AC-07-1~AC-07-4、AC-08-1~AC-08-4 全通过；兜底任务（`/internal:pending-cleanup`）校验用例通过；HTML/XML/CSV 全部无卸载命令明文 |
| M4 | GATE-01~GATE-08；§6.12 TRACE、§6.13 STARTUP 全量；Win7 RDP 与 Win8.1 各一轮；Win7 托盘最小样例结论已出 | TRACE、STARTUP、COMPAT（ENV-01/03/05/09） | AC-10-1~AC-10-4、AC-11-1~AC-11-5 全通过（AC-11-1 按 Win8+ 与 Win7 两档验收）；ETW 降级用例通过；嵌套与追加不产生重复条目 |
| M5 | GATE-01~GATE-08；B1~B6 全量；§6.10 I18N、§6.11 THEME、§6.14 PORTABLE、§6.15 CLI 全量；ENV-10/11/12/13/16 各一轮 | I18N、THEME、PORTABLE、CLI、UI（DPI）、DB（介质） | AC-09-1~AC-09-4、AC-12-1~AC-12-4、AC-14-1~AC-14-4 全通过；便携模式零系统写入；换盘符偏好保留；四个构建矩阵产物可安装/可运行 |
| M6 | 全量回归（184 条）+ §6.17 SAFE 全量重跑 + §6.19 COMPAT 全量 + §6.18 性能全量重测 + §8.2 GA 清单 | 全部 | 所有 P0 与 GA 范围 P1/P2 验收标准 100% 通过；无 S1/S2；覆盖率不低于 M5；性能无劣化 >15%；GA 门槛风险均已缓解或有经批准应急预案 |

### 8.2 GA 前检查清单（对应 `docs/RISKS.md` GA 门槛风险）

| 序 | 检查项 | 判据 | 关联风险 | 责任人 |
| --- | --- | --- | --- | --- |
| 1 | 破坏性专项全量重跑 | TC-SAFE-001~014 全通过；受保护项指纹零变化；样本覆盖系统目录、共享组件、服务/驱动/系统 COM | R-01 | QA |
| 2 | 白名单与默认勾选审计 | 从「清单生成 → 默认勾选 → 确认 → 执行 → 日志」全链路逐条核对；无绕过路径（含批量、托盘入口、CLI） | R-01、NFR-04 | QA + 架构师 |
| 3 | 内核驱动处置 | 驱动未随 GA 分发，或已具备签名/兼容性验证/应急卸载路径（P3 条件）；`TraceEnhancer` 未签名时不加载 | R-02 | 主理人 + 工程师 |
| 4 | 多版本矩阵 | §6.19 全部 8 条通过；Win7 已知限制写入发布说明；Win11 ARM64 无未处理异常 | R-06、R-13 | QA |
| 5 | Windows 7 渲染与托盘 | ENV-03/ENV-04 给出可读降级界面；托盘在 Win7 可用或已按 R-13 降级为「无托盘」并标注 | R-13 | QA + 工程师 |
| 6 | Clean-room 复核 | 仓库与产物中无参考产品的名称、图标、文案、格式、驱动二进制；发布说明含非关联声明；第三方资源许可证清单齐备 | R-08 | 产品经理 + 主理人 |
| 7 | 供应链 | GATE-06/GATE-07 全绿；SBOM 归档；无高危公告；无运行时下载执行代码路径 | R-10 | 主理人 |
| 8 | 代码签名与分发 | **GA 门槛**：产物已签名且 `signtool verify /pa /v` 通过；Defender 无告警；SmartScreen 提示情况记录在案。M1~M5 为未签名内部构建（Q-06），以 manifest 校验 + `sha256` 归档替代签名校验，并在发布说明中标注「内部构建」 | R-10 | 主理人 |
| 9 | 性能基线 | TC-PERF-001~009 全通过；与 M1 基线对比劣化 ≤15%；首次无缓存 ≤8s 记录在报告 | R-09 | QA |
| 10 | 日志与报告脱敏 | TC-LOG-004/005 通过；随机抽 3 份真实日志与 3 份导出文件人工复核无敏感信息；无出站网络连接 | R-12 | QA |
| 11 | `/uninstall_service` 与清理任务 | 执行后服务不存在、计划任务 `\rust-uninstaller\PendingDeleteCleanup` 已删除、重复执行幂等 | R-02、R-04 | QA |
| 12 | 版本一致性 | `VERSION`、README 徽章与页脚、`CHANGELOG.md`、应用内 `app-version-footer`、日志头部五处一致（`V1.0.0· build <yymmddhhmm>`） | NFR-06 | QA |
| 13 | 遗留缺陷评审 | 所有未关闭缺陷均为 S3/S4 且有产品经理签署的处置结论；无「已知问题」落在 P0 验收标准上 | 全部 | 主理人 |

---

## 9. 需求-测试追踪矩阵

### 9.1 功能需求

| 需求 | 里程碑 | 主要用例 | 章节 |
| --- | --- | --- | --- |
| FR-01 应用列表与扫描 | M1 | TC-SCAN-001~010、TC-PERF-001~003、TC-TRACE-001 | §6.1、§6.18 |
| FR-02 搜索与筛选 | M1 | TC-SEARCH-001~006、TC-PERF-004~005 | §6.2、§6.18 |
| FR-03 软件信息查看 | M1 | TC-DETAIL-001~007 | §6.3 |
| FR-04 卸载向导 | M2 | TC-UNINSTALL-001~009、TC-FORCE-007 | §6.4 |
| FR-05 残留清理 | M2 | TC-LEFTOVER-001~013、TC-SAFE-001~014 | §6.5、§6.17 |
| FR-06 强制卸载 | M3 | TC-FORCE-001~007 | §6.6 |
| FR-07 批量操作 | M3 | TC-BATCH-001~007、TC-STARTUP-011 | §6.7 |
| FR-08 导出与日志 | M3 | TC-EXPORT-001~007、TC-LOG-001~007 | §6.8、§6.9 |
| FR-09 多语言与主题 | M5 | TC-I18N-001~008、TC-THEME-001~006 | §6.10、§6.11 |
| FR-10 安装追踪器 | M4 | TC-TRACE-001~011 | §6.12 |
| FR-11 启动项管理 | M4 | TC-STARTUP-001~011 | §6.13 |
| FR-12 便携模式 | M5 | TC-PORTABLE-001~007、TC-SAFE-009 | §6.14、§6.17 |
| FR-13 权限与 UAC | M1 | TC-PERM-001~008、TC-SAFE-010~011 | §6.16、§6.17 |
| FR-14 命令行与系统集成 | M5 | TC-CLI-001~009 | §6.15 |

### 9.2 非功能需求

| 需求 | 主要用例 | 章节 |
| --- | --- | --- |
| NFR-01 性能 | TC-PERF-001~009、TC-SCAN-007/010、TC-SEARCH-001 | §6.18 |
| NFR-02 兼容性 | TC-COMPAT-001~008、TC-SCAN-006 | §6.19 |
| NFR-03 权限 | TC-PERM-001~008、TC-SAFE-009~011 | §6.16、§6.17 |
| NFR-04 安全与误删防护 | TC-SAFE-001~014、TC-LEFTOVER-001~008、TC-EXPORT-004/005 | §6.17、§6.5、§6.8 |
| NFR-05 可用性与无障碍 | TC-UI-001~011、TC-THEME-005、TC-THEME-006 | §6.20、§6.11 |
| NFR-06 可维护性与 i18n | TC-I18N-001~008、TC-SCAN-002、TC-SCAN-003、GATE-04 | §6.10、§3.2 |
| NFR-07 可靠性 | TC-DB-001~009、TC-SAFE-006、TC-CLI-004 | §6.21、§6.17 |
| NFR-08 合规与供应链 | GATE-06、GATE-07、GATE-08、§3.4 无网络行为检查、TC-CLI-007 | §3.2~§3.4 |

### 9.3 风险

| 风险 | 缓解验证用例 | 章节 |
| --- | --- | --- |
| R-01 误删系统关键项或共享组件 | TC-SAFE-001~014、TC-LEFTOVER-001~008、TC-FORCE-003/004 | §6.17、§6.5、§6.6 |
| R-02 驱动签名失败/BSOD/误报 | TC-TRACE-010、TC-CLI-004、§8.2 第 3 项 | §6.12、§8.2 |
| R-03 卸载器挂起导致卡死 | TC-UNINSTALL-002~004、TC-UNINSTALL-006、TC-BATCH-006 | §6.4、§6.7 |
| R-04 重启延迟删除失败或受机制限制 | TC-LEFTOVER-011/012、TC-SAFE-008/013、TC-PORTABLE-006、TC-DB-004/005 | §6.5、§6.17、§6.14、§6.21 |
| R-05 UAC 拒绝/权限不足/提权失败 | TC-PERM-001~008、TC-SAFE-009~011、TC-CLI-009、TC-DETAIL-003 | §6.16、§6.17 |
| R-06 Windows 版本与 ARM64 差异 | TC-COMPAT-001~008、TC-STARTUP-003/004、TC-TRACE-003/004、TC-SCAN-006 | §6.19、§6.13、§6.12 |
| R-07 图标提取失败与译文质量 | TC-SCAN-009、TC-I18N-001~008、TC-DETAIL-001 | §6.1、§6.10 |
| R-08 商标与知识产权合规 | §8.2 第 6 项、TC-EXPORT-001（无第三方格式复用） | §8.2 |
| R-09 性能退化 | TC-PERF-001~009、TC-SCAN-007/010、TC-SEARCH-001 | §6.18 |
| R-10 缺少签名或依赖漏洞 | GATE-06~GATE-08、§3.4 签名与 Defender 检查、§8.2 第 7/8 项 | §3.2~§3.4、§8.2 |
| R-11 范围蔓延导致延期 | §7.3 两轮上限、§8.1 门禁表（范围变更须更新 §6 与 §9） | §7.3、§8.1 |
| R-12 日志/报告泄露敏感信息 | TC-LOG-004~005、TC-EXPORT-001/004/005、TC-DETAIL-007、TC-CLI-007 | §6.9、§6.8、§6.3、§6.15 |
| R-13 Win7 图形后端与托盘兼容性 | TC-COMPAT-003/004、TC-TRACE-003、§8.2 第 5 项 | §6.19、§8.2 |

---

## 10. 测试报告模板与度量指标

### 10.1 里程碑测试报告模板

```markdown
# 测试报告 — <里程碑 / 版本>

## 1. 概要
- 报告日期 / 报告人：YYYY-MM-DD / 严过关（QA）
- 被测版本：vX.Y.Z（展示 `VX.Y.Z· build <yymmddhhmm>`）
- 环境矩阵：ENV-xx …（列出本轮实际使用的环境与快照编号）
- 门禁结果：GATE-01 … GATE-08（通过 / 失败 / 降级及降级原因）

## 2. 用例执行
- 执行用例：N 条 / 用例库 184 条（本轮范围见 §8.1）
- 通过 X / 失败 Y / 阻塞 Z / 未执行 W
- 覆盖率：core XX%（门禁 80%）| platform XX%（建议 60%）| app XX%（建议 40%）
- 关联需求覆盖：FR-xx 全部有执行记录；NFR-xx 全部有验证记录

## 3. 性能（同基准机 ENV-06，含缓存状态）
| 指标 | 阈值 | 本轮 P95 | 上轮 P95 | 偏差 | 判定 |
| --- | --- | --- | --- | --- | --- |
| 冷启动（缓存命中） | ≤2s | | | | |
| 冷启动（首次无缓存） | ≤8s（记录） | | | | |
| 阶段 A（万级、缓存预热） | ≤3s | | | | |
| 搜索响应 | ≤100ms | | | | |
| UI 帧率 | ≥30fps | | | | |
| 主线程单次阻塞 | ≤50ms | | | | |
| 常驻内存 | ≤300MB | | | | |
| 图标内存 LRU | ≤64MB | | | | |
数据集：条目数 / 安装键数 / 估算目录数 = …，采样次数 = …

## 4. 缺陷
- 新增：S1 x / S2 y / S3 z / S4 w；已关闭：…；遗留：…
- 路由分布：源码缺陷 → 工程师 n；测试缺陷 → QA n；需求澄清 → 产品经理 n
- 轮次：第 N 轮（上限 2 轮）

## 5. 已知问题（第 2 轮仍未通过项）
| 用例 ID | 级别 | 现象 | 影响 | 责任方 | 目标里程碑 |

## 6. 风险状态更新
- 本轮验证的缓解措施：R-xx（用例 ID，结论：已缓解 / 未缓解）
- 新发现风险（已登记 RISKS）：…

## 7. 结论与放行建议
- 里程碑退出条件达成情况：达成 / 未达成（逐条对照 §8.1）
- 建议：放行 / 有条件放行（列出条件）/ 阻断（列出阻断项）
```

### 10.2 度量指标

| 指标 | 定义 | 采集方式 | 目标 / 用途 |
| --- | --- | --- | --- |
| 用例通过率 | 通过数 ÷ 执行数 | 报告 §2 | 里程碑退出条件之一；M6 需 100%（P0 与 GA 范围） |
| 缺陷密度 | 缺陷数 ÷ 千行代码（KLOC）或 ÷ 百条用例 | 缺陷库 + `cargo llvm-cov` 行数 | 监控趋势；单模块 >3 倍均值即安排专项评审 |
| 缺陷移除率 | 里程碑内关闭数 ÷ 新增数 | 缺陷库 | <80% 说明修复产能不足，触发 §7.3 已知问题流程 |
| 逃逸缺陷 | 发布后 30 天内用户报告的、本应被本方案覆盖的缺陷 | 缺陷库（失败分析） | ≤5%；每个逃逸缺陷必须反向补充一条用例（§2.2 第 5 条） |
| S1/S2 占比 | S1+S2 缺陷数 ÷ 总缺陷数 | 缺陷库 | 占比上升说明测试左移不足，加强 L1 规则用例 |
| 覆盖率趋势 | core / platform / app 行覆盖率逐里程碑值 | `cargo llvm-cov`（分 crate 三条命令） | core 只升不降，低于上一里程碑即阻断（GATE-04）；platform/app 只记录趋势、跌破建议线（60%/40%）在里程碑评审说明，不阻断（GATE-05、§3.7） |
| 性能趋势 | NFR-01 八项指标逐里程碑 P95 | §5.5 基准脚本 | 劣化 >15% 即阻断 |
| 门禁通过率 | 首次提交一次通过的门禁数 ÷ 门禁总数 | CI 记录 | 低通过率说明本地校验不足，补 pre-commit |
| 测试自动化率 | 可自动执行用例数 ÷ 总用例数 | §6 表中 `核心`/`平台`/`UI` 标记 | ≥70%（L4 破坏性与兼容性用例允许手工 + 脚本辅助） |

**报告归档**：报告与原始数据（覆盖率 lcov、性能采样 CSV、日志、导出文件）写入 `/reports/<里程碑>/`，该目录已被 `.gitignore` 忽略，不入库；报告正文（Markdown）在里程碑评审后由主理人决定是否落库为 `docs/` 附件。

---

## 11. 与其他文档的一致性

1. **口径来源**：本文所有阈值引自 `docs/PRD.md` NFR-01~NFR-08 与 AC-01-1~AC-14-4；任何阈值调整必须先改 PRD，再改本文，顺序不可颠倒。
2. **门禁对齐**：§3.2 GATE-01~GATE-08 与 `docs/ARCHITECTURE.md` §15.3 逐条一致（其中 GATE-05 为趋势记录、不参与本次构建成败判定）；**GATE 编号仅指 §3.2 的 PR 门禁，全仓库不再使用 `GATE-09`**（T04 已清除 4 处悬空引用，并由 §1.1「门禁编号口径」与本条共同约束；里程碑 / VM 级判定归 §3.3、§3.4、§6.18~§6.21 与 §8.1）；§1.1 的 QG-01~QG-08「门禁位置」列已按语义逐一重写（不再误指 `GATE-06`/`GATE-07`）；本文 §3.6（`egui_kittest` 纳入范围与非阻断边界）与 §3.7（覆盖率适用范围与三条口径）已由 `docs/ARCHITECTURE.md` §6、§15.1 的 `egui_kittest` 行与 §15.3 同步采纳（commit 630b852），两侧口径一致、无待决项。
3. **规则对齐**：§6 用例的判定依据以 `docs/DATA-MODEL.md` §3（去重、分组、风险、默认勾选、规则 ID）、§5（删除阶段顺序）、§6（DDL 与迁移）、§7（数据生命周期）与 `docs/ARCHITECTURE.md` §8（策略网关）、§9（子系统）为准；本文不新增规则，只把规则变成可执行断言。
4. **风险回溯**：§9.3 与 `docs/RISKS.md` R-01~R-13 一一对应，满足 RISKS §4 第 4 条「用例编号须可回溯到风险 ID」的要求。
5. **命名与版本**：本文使用 `docs/QA-PLAN.md` 这一唯一名称（与 `docs/PRD.md` Q-03、`docs/ARCHITECTURE.md` §4.2/§15.7、README 文档索引一致），不使用带下划线的旧文档名写法；版本展示沿用 `V0.1.0· build 2612301639`。
6. **术语一致**：卸载向导、强制卸载、残留清理、安装追踪器（Install Tracker）、启动项管理（Startup Manager）、便携模式、隔离区、延迟删除队列、语义 id，均按 `docs/PRD.md` §9 术语表使用。
7. **不留空占位**：本文不含任何占位条目或悬空引用；所有「M1 实测后回写」的内容都写明了实测方法与判定口径，回写对象限定为实测数值与结论，不涉及未定义的需求。



