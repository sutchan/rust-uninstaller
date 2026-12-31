# 常见问题（FAQ）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/FAQ.md` |
| 产品版本 | `0.1.0`（修订 2） |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 规划稿：依据 `docs/PRD.md`、`docs/ARCHITECTURE.md`、`docs/RISKS.md` 编写，功能随 M1~M6 落地，最终行为以发布版本为准 |
| 目标读者 | 最终用户、IT 管理员、评估者 |
| 责任人 | 许清楚（产品经理） |
| 依据文档 | `docs/PRD.md`、`docs/ARCHITECTURE.md`、`docs/RISKS.md`、`docs/DATA-MODEL.md`、`docs/UI-UX-SPEC.md` |
| 关联文档 | `docs/USER-GUIDE.md`、`docs/CLI-REFERENCE.md` |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0（修订 1） | 许清楚 | 初版：25 条常见问题，按「权限 / 卸载与残留 / 强制卸载与批量 / 安装追踪 / 启动项 / 便携与介质 / 平台与兼容 / 数据隐私与恢复 / 反馈」九组组织，每条给结论、依据与操作 |
| 2026-12-30 | v0.1.0（修订 2） | 许清楚 | 按 QA 完整性审计修正：新增 J 组「联网、安装与升级」，补 Q-26（是否联网/上传数据）与 Q-27（安装、升级与便携包），共 27 条；修正 Q-03 中指向 `docs/USER-GUIDE.md` 的失效锚点（改为 `USER-GUIDE.md#34-卸载应用卸载向导`）；Q-19 与 Q-26 互链；版本与 build 不变 |
| 2026-12-30 | v0.1.0（修订 3） | 许清楚 | 按用户裁决 D5~D8 回写：Q-01/Q-02 改为标准安装版拒绝 UAC 不启动进程、只读降级仅限 asInvoker 形态，并列只读功能清单与写操作拦截清单；Q-05 超时改为不自动执行破坏性动作；Q-04/Q-08/Q-22 默认勾选口径改为 `safe && !locked`；Q-12 补 `partial_path` 强制 `risk >= caution` 与等级 2/3 确认；Q-13 改为便携零例外硬约束（含启动项启停/增删禁用、Win7 托管启动项禁用）；Q-14 标注 Win7 托管仅标准安装版；版本与 build 不变 |

> 每条问答的结论均可回溯到需求或设计文档：**需求依据**在 `docs/PRD.md`（FR/NFR/AC 编号），**技术依据**在 `docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md`，**风险与限制**在 `docs/RISKS.md`。本文不承诺文档之外的任何行为。

---

## 目录

- [A. 权限与账户](#a-权限与账户)
  - [Q-01 为什么需要管理员权限？](#q-01-为什么需要管理员权限)
  - [Q-02 拒绝 UAC 会怎样？](#q-02-拒绝-uac-会怎样)
- [B. 卸载与残留清理](#b-卸载与残留清理)
  - [Q-03 为什么卸载后仍有残留？](#q-03-为什么卸载后仍有残留)
  - [Q-04 残留清理是否承诺 100%？](#q-04-残留清理是否承诺-100)
  - [Q-05 卸载器卡住或失败怎么办？](#q-05-卸载器卡住或失败怎么办)
  - [Q-06 什么是延迟删除？哪些内容会走它？](#q-06-什么是延迟删除哪些内容会走它)
  - [Q-07 重启后仍未删除怎么办？](#q-07-重启后仍未删除怎么办)
- [C. 强制卸载与批量操作](#c-强制卸载与批量操作)
  - [Q-08 强制卸载会删除什么？是否安全？](#q-08-强制卸载会删除什么是否安全)
  - [Q-09 为什么 Edge 只能强制卸载？](#q-09-为什么-edge-只能强制卸载)
  - [Q-10 批量卸载为什么仅限 Microsoft Store 应用？](#q-10-批量卸载为什么仅限-microsoft-store-应用)
- [D. 安装追踪（Install Tracker）](#d-安装追踪install-tracker)
  - [Q-11 为什么 Win7 上安装追踪可能不可用？](#q-11-为什么-win7-上安装追踪可能不可用)
  - [Q-12 为什么部分路径标 `partial_path`？](#q-12-为什么部分路径标-partial_path)
  - [Q-13 便携版为什么不能使用 Install & Trace？](#q-13-便携版为什么不能使用-install--trace)
- [E. 启动项管理](#e-启动项管理)
  - [Q-14 启动项禁用为何在 Win7 与任务管理器不同？](#q-14-启动项禁用为何在-win7-与任务管理器不同)
  - [Q-15 为什么 UWP 启动项「可能不完整」？](#q-15-为什么-uwp-启动项可能不完整)
- [F. 便携模式与只读介质](#f-便携模式与只读介质)
  - [Q-16 只读介质下如何处理？](#q-16-只读介质下如何处理)
- [G. 平台与兼容性](#g-平台与兼容性)
  - [Q-17 支持哪些 Windows 版本与架构？为什么没有 macOS / Linux？](#q-17-支持哪些-windows-版本与架构为什么没有-macos--linux)
  - [Q-18 启动时报 OpenGL 错误，或托盘图标不见了？](#q-18-启动时报-opengl-错误或托盘图标不见了)
- [H. 数据、隐私与恢复](#h-数据隐私与恢复)
  - [Q-19 报告或日志是否含敏感信息？](#q-19-报告或日志是否含敏感信息)
  - [Q-20 日志在哪里？怎么保存日志？](#q-20-日志在哪里怎么保存日志)
  - [Q-21 误删了注册表或文件如何恢复？](#q-21-误删了注册表或文件如何恢复)
  - [Q-22 有哪些误删保护？](#q-22-有哪些误删保护)
  - [Q-23 如何彻底移除本工具及其数据？](#q-23-如何彻底移除本工具及其数据)
- [I. 反馈渠道](#i-反馈渠道)
  - [Q-24 杀软或 SmartScreen 误报如何反馈？](#q-24-杀软或-smartscreen-误报如何反馈)
  - [Q-25 如何反馈 Bug 或功能请求？](#q-25-如何反馈-bug-或功能请求)
- [J. 联网、安装与升级](#j-联网安装与升级)
  - [Q-26 本工具会联网或上传数据吗？](#q-26-本工具会联网或上传数据吗)
  - [Q-27 如何安装、升级或使用便携包？](#q-27-如何安装升级或使用便携包)
- [参考文档](#参考文档)

---

## A. 权限与账户

### Q-01 为什么需要管理员权限？

**简明结论**：卸载、清理残留、删除服务/驱动、修改 HKLM 与被保护目录下的文件，都要求管理员令牌；标准安装版通过应用清单声明 `requireAdministrator`，启动即请求提权；便携版以便携零例外硬约束运行，需管理员权限的动作禁用并提示改用标准安装版。

**依据 / 操作**

- 需求：`docs/PRD.md` FR-13 规则 1/2、NFR-03（最小权限原则）。标准安装版是「启动即提权」，便携版是「`asInvoker` + 程序目录 `data\` 内读写 + 零系统写入」，两种形态是**两条构建配置**，不做运行期降权（FR-13 规则 5、Q-09、Q-11、Q-12）。
- asInvoker 形态下的只读浏览、搜索、排序、详情与跳转（注册表跳转除外）及 HTML 导出不需要管理员权限（NFR-03、AC-13-2）。
- 技术实现：`docs/ARCHITECTURE.md` §6.6（清单声明与提权流程）；便携版不通过提权子进程写系统。

**相关文档**：`docs/USER-GUIDE.md` [2.5 权限与 UAC 说明](USER-GUIDE.md#25-权限与-uac-说明)、`docs/PRD.md` FR-13、Q-11。

### Q-02 拒绝 UAC 会怎样？

**简明结论**：标准安装版拒绝 UAC 时 Windows **不启动进程**，不进入只读模式；只读降级只发生在 asInvoker 形态（便携版、非管理员组登录、策略禁止提权），程序不崩溃、写操作全部拦截并说明原因，只读功能继续可用。

**依据 / 操作**

- **标准安装版**（`requireAdministrator`）：用户拒绝提权时 Windows 不创建进程，因此不存在「启动后只读」分支（`docs/PRD.md` FR-13 规则 1、AC-13-1、Q-11；QA B1/TC-PERM-001 口径不变）。需要只读使用时请改用便携版、以非管理员组登录或处于策略禁止提权的环境。
- **asInvoker 形态**：权限不足或拒绝 UAC（`ERROR_CANCELLED`，0x800704C7 / 1223）后，`permission-banner` 常驻并解锁「以管理员身份重新启动」；**只读功能清单**＝浏览、搜索、排序、详情与跳转（注册表跳转除外）、HTML 导出，100% 可用；**写操作拦截清单**＝卸载、残留清理、强制删除、批量操作、启动项启停/增删、安装追踪、服务/计划任务与 HKLM/受保护目录写入、注册表跳转，100% 拦截并给出明确提示（`docs/PRD.md` FR-13 规则 3、AC-13-2；`docs/UI-UX-SPEC.md` §4.10）。
- 若策略禁止或再次被拒绝，横幅追加一行原因，不弹模态、不循环提权（`docs/UI-UX-SPEC.md` §4.10）。
- 便携版在受限动作时提示「需管理员权限，改用标准安装版」，不弹出提权子进程（FR-13 规则 2、Q-12）。

**相关文档**：`docs/PRD.md` AC-13-1~AC-13-3、Q-11、Q-12、`docs/RISKS.md` R-05。

---

## B. 卸载与残留清理

### Q-03 为什么卸载后仍有残留？

**简明结论**：自带卸载器常有意保留用户配置、共享运行库或缓存；如果没有安装追踪数据，只能靠启发式规则识别，覆盖范围有限。

**依据 / 操作**

- 残留识别优先级：Install Tracker 追踪记录（`traced`，最高置信度）> 启发式匹配（`heuristic`），两者结果合并去重（`docs/PRD.md` FR-05 规则 1）。
- 启发式范围有限且有意保守：安装路径残留、程序名/发布者关键字匹配、`Program Files`/`ProgramData`/`AppData`/桌面/开始菜单/临时目录，以及 Uninstall 残留、`App Paths`、`Classes`、COM 与外壳扩展相关键（FR-05 规则 2）。
- 想提高命中率：**安装前**先用 Install & Trace 追踪，再安装；卸载时复核清单会以追踪残留为主体（FR-04 规则 5）。

**相关文档**：`docs/USER-GUIDE.md` [3.4 卸载应用（卸载向导）](USER-GUIDE.md#34-卸载应用卸载向导)、[3.7 安装追踪](USER-GUIDE.md#37-安装追踪)。

### Q-04 残留清理是否承诺 100%？

**简明结论**：**不承诺**。产品目标中已明确「覆盖度以追踪数据与启发式规则的实际命中为界，不承诺 100% 检出」，界面与文档都不得作全覆盖承诺。

**依据 / 操作**

- 需求：`docs/PRD.md` §1.2 产品目标第 2 条。
- 与之配套的保守策略：默认勾选集合严格等于 `safe && !locked`、`caution`/`critical` 默认不勾选且需二次确认、受保护发布者与用户排除通过 `locked` 置位且不可勾选（FR-05 规则 3、4；AC-05-2、AC-05-3）。
- 无法还原的追踪路径记 `partial_path`、强制 `risk >= caution` 且**不进入默认勾选**（AC-10-3、Q-13）。宁可少删，也不静默扩大删除范围。

**相关文档**：`docs/PRD.md` FR-05、`docs/RISKS.md` R-01（误删系统关键项）。

### Q-05 卸载器卡住或失败怎么办？

**简明结论**：等超时倒计时结束后，向导会给出「继续等待 / 终止卸载器 / 转为强制删除」三条路；卸载器缺失或命令解析失败时直接引导强制删除。

**依据 / 操作**

- 默认超时 600 秒（10 分钟），可在偏好设置调为 60~3600 秒；超时前有倒计时（`docs/PRD.md` FR-04 规则 2；`docs/UI-UX-SPEC.md` §4.1、§4.8）。
- 超时后**不自动执行破坏性动作**：弹窗无默认聚焦的破坏性按钮，用户未响应时暂停等待；「终止卸载器」为推荐项但不默认聚焦，仅当用户显式选择后才终止整棵进程树（含 `msiexec` 等子进程）；「转为强制删除」须显式选择，随后照常做残留扫描（`docs/PRD.md` FR-04 规则 2、AC-04-2、Q-14；`docs/ARCHITECTURE.md` §5.4、§6.2）。
- 卸载器返回非 0 但磁盘残留已减少 → 提示部分完成并继续残留扫描；路径缺失或命令解析失败 → 提示并引导「强制删除」（FR-04 异常分支）。

**相关文档**：`docs/PRD.md` AC-04-2、`docs/RISKS.md` R-03。

### Q-06 什么是延迟删除？哪些内容会走它？

**简明结论**：当文件/目录被占用无法立即删除时，按**类型分流**：文件登记 Windows 原生重启删除机制，目录进入本产品自有队列，重启后由兜底任务清理并写回执。

**依据 / 操作**

- **文件**：`MoveFileExW(MOVEFILE_DELAY_UNTIL_REBOOT)`（走 `PendingFileRenameOperations`，仅文件级可靠，按深路径优先登记）。
- **目录**：不依赖上述机制，写入 SQLite 队列 `pending_deletes`，由开机计划任务 `\rust-uninstaller\PendingDeleteCleanup`（`TASK_TRIGGER_BOOT`、`SYSTEM` 身份，调用内部参数 `/internal:pending-cleanup`）自底向上删除空目录树，并逐条写 `state`（done/failed）、`attempts`、`last_error` 回执。
- 结算：下次启动时在 `pending-delete-panel` 展示未完成项，可「重试 / 打开所在目录 / 打开日志」。
- 需求依据：`docs/PRD.md` FR-05 规则 5、AC-05-4、Q-01 裁定；技术依据：`docs/ARCHITECTURE.md` §9.3。

**相关文档**：`docs/DATA-MODEL.md` §2.8 `PendingDeleteEntry`、`docs/RISKS.md` R-04。

### Q-07 重启后仍未删除怎么办？

**简明结论**：在 `pending-delete-panel` 查看失败原因并重试；便携模式或任务计划被策略禁用时，兜底降级为「下次登录后由本程序执行」，不承诺重启即完成。

**依据 / 操作**

- `pending-delete-panel` 展示：路径/键、大小、首次失败时间、错误码的人话描述、尝试次数与状态（`docs/UI-UX-SPEC.md` §4.4）。
- 失败项保留到用户处理或 90 天后在界面提示手动处理（`docs/DATA-MODEL.md` §7）。
- 便携模式不创建 `PendingDeleteCleanup` 计划任务，重启兜底降级为「下次登录后由本程序执行」，面板会明示该差异（`docs/PRD.md` FR-12 规则 2）。
- 若兜底任务本身因策略禁用/权限不足创建失败：降级为「仅在下次启动时尝试」（`docs/ARCHITECTURE.md` §9.3）。
- 仍无法删除时：在安全模式下手工删除，或按日志错误码排查占用（`docs/PRD.md` FR-05 异常分支）。

**相关文档**：`docs/PRD.md` AC-05-4、`docs/ARCHITECTURE.md` §10.3。

---

## C. 强制卸载与批量操作

### Q-08 强制卸载会删除什么？是否安全？

**简明结论**：它**跳过软件自带卸载器**，按复核清单删除服务与驱动、COM 与外壳扩展、文件关联、快捷方式、任务计划以及文件与注册表残留；是否安全取决于**你在复核窗口勾了什么**——默认勾选集合严格等于 `safe && !locked`，`critical` 项必须逐一确认。

**依据 / 操作**

- 分组：`Services & Drivers`、`COM & Shell Extensions`、`File Associations`、`Shortcuts`、`Scheduled Tasks`，加上文件与注册表残留（`docs/PRD.md` FR-06 规则 1、2；AC-06-2）。
- 安全机制：进入前二次确认「将跳过软件自带卸载程序，直接删除所选内容」；`critical` 项默认不勾选且需输入名称确认（默认开启 `cleanup.confirm_critical_typing`）；服务项展示原启动类型、运行状态与依赖项；注册表分支删除前自动导出 `.reg` 备份；命中白名单的项 `locked` 不可勾选（FR-06 规则 4、AC-06-4；NFR-04）。
- 不调用任何 `UninstallString`（AC-06-1）；取消固定（unpin）是 best-effort，排在所有文件删除之前，失败记 Warn 且继续删除（AC-06-3）。

**相关文档**：`docs/USER-GUIDE.md` [3.5 强制卸载](USER-GUIDE.md#35-强制卸载)、`docs/RISKS.md` R-01。

### Q-09 为什么 Edge 只能强制卸载？

**简明结论**：这是**固化的产品规则**（规则 ID `rule.forced-only.microsoft-edge`），用于避免普通卸载流程与 Edge 的自我修复机制冲突；同时用严格判定条件防止误伤。

**依据 / 操作**

- 判定条件：发布者为 `Microsoft Corporation` **且**名称匹配 `Microsoft Edge*`（含 `Microsoft Edge WebView2 Runtime`）；命中后该条目 `forced_only = true`，列表与向导中不提供普通卸载入口。单纯名称含 "Edge" 的第三方软件不会被误判（`docs/PRD.md` FR-04 规则 6、FR-06 规则 5）。
- 在向导中选中此类条目会自动改走强制删除流程；批量中含此类条目会自动分流并记录（FR-07 异常分支）。

**相关文档**：`docs/DATA-MODEL.md` §3.5 规则 ID 表、`docs/ARCHITECTURE.md` §14 F-05。

### Q-10 批量卸载为什么仅限 Microsoft Store 应用？

**简明结论**：与参考产品 v3.8.2 的现状保持一致：`Batch Uninstall` 只对 Store 应用开放；桌面应用的批量走 `Batch Force Removal`。

**依据 / 操作**

- 规则：`docs/PRD.md` FR-07 规则 2；`docs/DATA-MODEL.md` §2.10 语义约束（`BatchUninstall` 只接受 `group == Store` 的目标，其它返回 `Skipped` 并提示分流）。
- 界面约束：所选含非 Store 项时，`batch-action-bar` 的 `Batch Uninstall` 按钮禁用并说明原因（`docs/UI-UX-SPEC.md` §4.5）。
- 「为何不扩展」：该问题登记为待用户确认项 Q-04（若扩展将改变 FR-07 范围与 M3 工作量），当前基线维持现状（`docs/PRD.md` §8 Q-04）。

**相关文档**：`docs/USER-GUIDE.md` [3.6 批量操作](USER-GUIDE.md#36-批量操作)。

---

## D. 安装追踪（Install Tracker）

### Q-11 为什么 Win7 上安装追踪可能不可用？

**简明结论**：Win7 上现代的 `Microsoft-Windows-Kernel-File` / `Kernel-Registry` 提供者字段覆盖不足，必须退化为 `NT Kernel Logger` **独占会话**；该会话全系统唯一，被别的工具占用时就无法追踪，程序会直接说明原因而不是假装成功。

**依据 / 操作**

- 规则：`docs/PRD.md` FR-10 异常分支、Q-02 裁定、AC-10-3；技术细节：`docs/ARCHITECTURE.md` §9.4、§6.7。
- 被占用（`StartTraceW` 返回 `ERROR_ALREADY_EXISTS`）时界面提示「当前系统上追踪不可用（会话被占用）」；系统策略禁用 ETW 或权限不足同样给出明确原因，程序不崩溃。
- 处理：关闭占用该会话的工具（如进程监视器）后重试，或改在 Win8 及以上环境追踪。
- 追踪覆盖不足时 `TraceSession.degraded = true` 并列明降级原因，界面显示「追踪可能不完整」。

**相关文档**：`docs/RISKS.md` R-06、`docs/ROADMAP.md` 第 5 节第二级裁剪。

### Q-12 为什么部分路径标 `partial_path`？

**简明结论**：事件字段缺失或注册表根键映射缺失时，路径无法完整还原；程序会标注 `partial_path` 并提示「追踪可能不完整」，这类条目强制 `risk >= caution`（默认 `caution`，系统路径升 `critical`）、**不进入清理的默认勾选**。

**依据 / 操作**

- 规则：`docs/PRD.md` FR-10 异常分支、AC-10-3、Q-13；实现：`docs/ARCHITECTURE.md` §9.4（`partial_path` 与 `Resolved::Unresolved`）、§6.7（注册表路径需「会话开始前根键指针→路径映射」）。
- 处理：生成 `CleanupItem{selected:false}`，默认不勾选；你可以在复核窗口人工核对后手动勾选，并按 `caution`/`critical` 走等级 2/3 确认。
- 设计取向：宁可标记为不完整，也不把不确定路径当作确定残留删除。

**相关文档**：`docs/DATA-MODEL.md` §2.6 `TraceRecord`（`resolved` / `resolved_partial`）。

### Q-13 便携版为什么不能使用 Install & Trace？

**简明结论**：便携模式承诺**零例外硬约束**——主进程与任何子进程均不写 `HKCU`/`HKLM`、不安装系统服务与计划任务、不注册右键扩展；而右键入口、追踪服务与需管理员权限的动作均触及系统级区域，因此被整体禁用并提示改用标准安装版。

**依据 / 操作**

- 规则：`docs/PRD.md` FR-12 规则 1、2，FR-13 规则 2，AC-12-1、AC-12-3、Q-12；界面：`docs/UI-UX-SPEC.md` §4.6、§4.9（入口禁用并显示原因）。
- 同时被禁用：`/uninstall_service` 等服务相关动作、`PendingDeleteCleanup` 计划任务、`tray-menu` 与右键扩展入口、启动项启用/禁用/删除/新增、Win7 托管启动项禁用，以及所有需管理员权限的清理动作；不通过 `/internal:apply-op` 等提权子进程写系统。
- 便携版仍可正常进行只读浏览、搜索、排序、详情与跳转（注册表跳转除外）及导出 HTML，以及程序目录 `data\` 内的偏好设置。
- 若确需追踪或系统级操作：改用标准安装版（管理员会话下追踪本身不依赖常驻服务，见 FR-10 规则 1）。

**相关文档**：`docs/USER-GUIDE.md` [2.2 便携版](USER-GUIDE.md#22-便携版)、`docs/PRD.md` FR-12。

---

## E. 启动项管理

### Q-14 启动项禁用为何在 Win7 与任务管理器不同？

**简明结论**：Windows 7 的任务管理器**没有「启动」页**，系统也没有 `StartupApproved` 机制；因此 Win7 上的禁用由本工具托管，界面会明确标注，且**不承诺**与任务管理器一致。

**依据 / 操作**

- Win8 及以上：写 `HKCU/HKLM\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\{Run,Run32,StartupFolder,StartupFolder32}` 的 `REG_BINARY` 首字节（`0x02` 启用 / `0x03` 禁用），与任务管理器「启动」页同源，互不覆盖状态（`docs/PRD.md` FR-11 规则 3、AC-11-1）。
- Win7（仅标准安装版）：记录到自有存储 `startup_disabled`，并把条目从 Run 键移入备份键 `HKCU\Software\rust-uninstaller\DisabledStartup`；界面标注「此系统版本无系统级启停，禁用由本工具托管」（AC-11-1 的 Win7 分档）；便携版按零注册表写入硬约束禁用该动作并提示改用标准安装版（Q-12）。
- 任务计划项例外：以其自身启用状态为准（与任务计划程序一致），无需重启（FR-11 规则 3）。

**相关文档**：`docs/PRD.md` Q-10 裁定、`docs/ARCHITECTURE.md` §9.5、§15.5。

### Q-15 为什么 UWP 启动项「可能不完整」？

**简明结论**：Windows 没有面向第三方的 UWP 启动项全局枚举 API（WinRT 的 `StartupTask` 只能查本包），因此本工具只能**尽力探测**并如实标注不完整。

**依据 / 操作**

- 探测方式：任务计划（作者/路径含包族名）配合 `SystemAppData` 与 `StartupApproved` 的存在性探测（`docs/PRD.md` FR-11 规则 1；`docs/ARCHITECTURE.md` §6.5）。
- 规则：探测受限或未识别到任何 UWP 项时，界面必须出现「UWP 启动项可能不完整」提示（**不得**以空白列表表示「不存在」），并在日志中可查到探测结果（AC-11-5）。
- 无法完整枚举的降级口径已登记为风险 R-06（`docs/RISKS.md`）。

**相关文档**：`docs/ARCHITECTURE.md` §14 F-03、`docs/PRD.md` Q-10。

---

## F. 便携模式与只读介质

### Q-16 只读介质下如何处理？

**简明结论**：程序可以启动，但降级为只读运行：配置变更只在内存生效、退出时提示未保存，不会崩溃。

**依据 / 操作**

- 触发：便携模式写入探测失败（`ERROR_ACCESS_DENIED` / `ERROR_WRITE_PROTECT`）（`docs/ARCHITECTURE.md` §9.6）。
- 表现：`portable-status-bar` 显示「只读运行：设置变更不会保存」；需写盘的功能被禁用并提示（`docs/PRD.md` FR-12 规则 4、AC-12-4）。
- 处理：换到可写介质，或把程序目录放到用户可写路径（如 `D:\Tools\rust-uninstaller\`）后重新运行。
- 附带影响：`cache.db` 所在介质若为 FAT32/exFAT/部分 SMB（不支持 WAL），程序会自动回退 `journal_mode=DELETE` 并记 Info 日志，功能不受影响（`docs/ARCHITECTURE.md` §9.6）。

**相关文档**：`docs/USER-GUIDE.md` [2.2 便携版](USER-GUIDE.md#22-便携版)、`docs/PRD.md` FR-12。

---

## G. 平台与兼容性

### Q-17 支持哪些 Windows 版本与架构？为什么没有 macOS / Linux？

**简明结论**：支持 Windows 11 / 10 / 8.1 / 8 / 7（SP1），x86 与 x64；Win11 ARM64 通过 x64 模拟运行。**明确不支持** macOS、Linux、Windows XP 与 Vista。

**依据 / 操作**

- 兼容性矩阵：`docs/PRD.md` NFR-02。
- 非目标：`docs/PRD.md` §1.5「非目标」明确排除 macOS 与 Linux 移植、Windows XP/Vista 支持。
- 预留扩展：核心扫描、清理与追踪通过平台抽象接口隔离，便于将来扩展，但**本版本不交付非 Windows 实现**（NFR-02）；非 Windows 平台抽象实现列在 `docs/ROADMAP.md` 第 5 节第一级裁剪项中。
- 原生 ARM64 编译列为 P3，不纳入 v1.0 门槛。

**相关文档**：`docs/USER-GUIDE.md` [1. 系统要求与兼容性](USER-GUIDE.md#1-系统要求与兼容性)、`docs/ARCHITECTURE.md` §7.1。

### Q-18 启动时报 OpenGL 错误，或托盘图标不见了？

**简明结论**：GUI 使用 glow（OpenGL）渲染后端，需要 OpenGL ≥ 2.0；部分 Win7 机器只有系统默认 GL 1.1，或处于 RDP 远程会话，程序会进入**独立错误界面**并给出建议，不会白屏或静默退出。托盘不可用时降级为「无托盘，仅主窗口」。

**依据 / 操作**

- GL 不足：错误界面说明「系统图形驱动不支持 OpenGL 2.0」并给三项建议（更新显卡驱动 / 改用本机会话 / 使用 CLI 参数）与「保存日志」（`docs/UI-UX-SPEC.md` §5.1）。
- 托盘不可用（`capabilities.tray_available == false`，含 Win7 待验证与 Shell 通知区不可用）：不创建托盘图标与 `tray-menu`；偏好设置中「最小化到托盘」被禁用并附原因；关闭主窗口即退出；主窗口功能与 Install & Trace 入口不受影响（`docs/UI-UX-SPEC.md` §4.9、§5.1）。
- 两项均登记在 `docs/RISKS.md` R-13，M1 首周在 Win7 SP1 实机（含 RDP 会话）实测并记录到 NFR-02 矩阵。

**相关文档**：`docs/RISKS.md` R-13、`docs/ARCHITECTURE.md` §6.8、§15.5。

---

## H. 数据、隐私与恢复

### Q-19 报告或日志是否含敏感信息？

**简明结论**：导出文件与日志**不含卸载命令明文**，且命令行中的敏感参数值、用户名均会脱敏；但文件本身包含**本机软件清单信息**，分享前请自行判断。

**依据 / 操作**

- HTML/XML/CSV 结构上不包含卸载命令字段；日志只记 `command_sanitized`（`docs/PRD.md` FR-08 规则 1；`docs/DATA-MODEL.md` §4.4）。
- 参数名匹配 `password`、`passwd`、`pwd`、`token`、`secret`、`key`、`license`、`licence`、`serial`、`activation`、`/p:`、`/pass` 时，其值替换为 `***`；`C:\Users\<name>` 替换为 `C:\Users\%USER%`；注册表值数据不写入日志正文（`docs/DATA-MODEL.md` §4.4）。
- 导出/保存前界面固定提示「导出文件包含本机软件清单信息，请谨慎分享」（R-12 缓解措施 4）。
- 注册表 `.reg` 备份文件本身包含完整注册表内容，界面提示「备份含完整注册表内容」。
- 隐私边界：所有数据仅存本机数据根，无任何上传路径（NFR-08、`docs/DATA-MODEL.md` §7）。

**相关文档**：`docs/RISKS.md` R-12、`docs/USER-GUIDE.md` [4.2 日志与导出的脱敏](USER-GUIDE.md#42-日志与导出的脱敏)；是否联网与遥测见 Q-26。

### Q-20 日志在哪里？怎么保存日志？

**简明结论**：日志在数据根的 `logs\` 目录；可在 `log-viewer` 里过滤、复制并「保存日志文件…」，也可点「打开日志目录」。

**依据 / 操作**

- 位置：安装模式 `%LOCALAPPDATA%\rust-uninstaller\logs\`（`session-<ts>.log` 与 `crash-<ts>.log`）；便携模式 `<exe>\data\logs\`（`docs/DATA-MODEL.md` §6；`docs/ARCHITECTURE.md` §9.6）。
- 保留：运行日志默认保留最近 10 个会话（`logging.retention_sessions`），崩溃日志最近 10 个（NFR-07、`docs/DATA-MODEL.md` §7）。
- 级别：Error / Warn / Info / Debug，默认 Info，切换即时生效；保存的日志文件含版本与 build 号（`docs/PRD.md` FR-08 规则 4、AC-08-4）。
- `log-viewer` 顶部固定显示版本与 build、系统版本与架构、运行模式、是否提权、能力降级清单（`docs/UI-UX-SPEC.md` §4.7）。

**相关文档**：`docs/USER-GUIDE.md` [3.9 导出与日志](USER-GUIDE.md#39-导出与日志)。

### Q-21 误删了注册表或文件如何恢复？

**简明结论**：注册表用删除前自动生成的 `.reg` 备份导入恢复；文件只有在**开启隔离区**（默认关闭）的前提下、且在保留期内才能取回，否则需依靠系统还原点或重装软件。

**依据 / 操作**

- 注册表：`.reg` 备份位于 `%LOCALAPPDATA%\rust-uninstaller\backups\<session>\<seq>-<hash>.reg`（便携模式在 `<exe>\data\backups\`），格式为 UTF-16LE 的 `Windows Registry Editor Version 5.00`，可双击导入；备份路径写入日志（`docs/PRD.md` FR-05 规则 6；`docs/ARCHITECTURE.md` ADR-008）。
- 文件：开启 `cleanup.quarantine_files` 后，删除前会把文本类/小文件（≤8MB）移入 `quarantine\<session>\<相对路径>`，保留 7 天或最近 10 份会话；到期自动清理且清理前记 Info 日志（FR-05 规则 7、AC-05-5）。
- 找回被删项清单：在 `log-viewer` 与卸载会话记录中按路径/键回溯。
- 若备份写入失败，程序会**中止**该分支的注册表删除，不会在无备份的情况下删除（FR-05 异常分支）。

**相关文档**：`docs/USER-GUIDE.md` [4.3 备份、隔离区与恢复](USER-GUIDE.md#43-备份隔离区与恢复)。

### Q-22 有哪些误删保护？

**简明结论**：四层——内置白名单与用户排除列表、三级风险分级与默认最小勾选、分级二次确认、删除前备份与隔离区。

**依据 / 操作**

1. **白名单 / 排除列表**：命中内置系统关键路径与发布者白名单、或你的排除列表（路径/发布者/键模式）的项标 `locked`，不可勾选、不可执行，仅说明原因（`docs/PRD.md` FR-05 规则 4、AC-05-3；NFR-04）。
2. **风险分级 + 默认勾选 `safe && !locked`**：`caution` 与 `critical` 默认不勾选，受保护发布者与用户排除通过 `locked` 置位（FR-05 规则 3、AC-05-2）。
3. **确认阶梯**：等级 1 单按钮确认；等级 2 需勾选「我已了解风险」；等级 3 需输入应用名或服务名精确匹配；确认按钮不默认聚焦（防 Enter 误触）（NFR-04、`docs/UI-UX-SPEC.md` §5.2）。
4. **备份与隔离区**：注册表删除前 `.reg` 备份；可选隔离区（默认关闭）提供 7 天内人工恢复窗口（FR-05 规则 6、7）。
- 另有执行顺序保障：固定阶段顺序（先 unpin、再删文件、后删目录与注册表分支），重解析点只删链接本身不递归目标（`docs/ARCHITECTURE.md` ADR-009、§9.3）。

**相关文档**：`docs/RISKS.md` R-01、`docs/USER-GUIDE.md` [4.4 误删保护](USER-GUIDE.md#44-误删保护)。

### Q-23 如何彻底移除本工具及其数据？

**简明结论**：三步——先卸载可选服务与计划任务，再从 Windows「应用/功能」卸载程序，最后手工删除数据目录。

**依据 / 操作**

1. 运行 `RemoveService.cmd`，或执行 `rust-uninstaller.exe /uninstall_service`（卸载可选追踪服务与 `\rust-uninstaller\PendingDeleteCleanup` 计划任务；重复执行幂等）。
2. 在 Windows「应用/功能」中卸载 rust-uninstaller（卸载程序会清理本工具创建的计划任务，含 `PendingDeleteCleanup`）。
3. 手工删除 `%APPDATA%\rust-uninstaller` 与 `%LOCALAPPDATA%\rust-uninstaller`（便携模式删除程序目录与 `data\`）。
- 注意：删除数据目录会一并删除 `backups\` 中的 `.reg` 备份与 `logs\` 中的排障日志，请先确认不再需要。

**相关文档**：`docs/USER-GUIDE.md` [4.5 彻底移除本工具与数据](USER-GUIDE.md#45-彻底移除本工具与数据)、`docs/PRD.md` FR-12 规则 3。

---

## I. 反馈渠道

### Q-24 杀软或 SmartScreen 误报如何反馈？

**简明结论**：先核验副本来源与校验值，再按反馈流程提交误报信息；**不要**为了运行来路不明的副本而关闭安全软件。

**依据 / 操作**

- 产品侧已知风险：可选内核驱动（P3）被安全软件拦截或误报、无代码签名时触发 SmartScreen 警告（`docs/RISKS.md` R-02、R-10）。
- 防护基线：GA 版本进行代码签名，发布产物附带校验值（sha256）与构建来源说明；不进行运行时下载与执行（NFR-08、`docs/ARCHITECTURE.md` §15.4）。
- 反馈时请附：版本与 build（`app-version-footer` 显示 `V0.1.0· build 2612301639` 形式的字符串）、系统版本与架构、安全软件名称与拦截提示原文、安装包 sha256 与来源。提交渠道见 `.github/CONTRIBUTING.md`。
- 若确属误报，登记到风险 R-02/R-10 并随版本说明公告（`docs/RISKS.md` 应急预案）。

**相关文档**：`docs/RISKS.md` R-02、R-10；`docs/PRD.md` NFR-08。

### Q-25 如何反馈 Bug 或功能请求？

**简明结论**：通过项目仓库的反馈渠道提交（渠道与模板见 `.github/CONTRIBUTING.md`）；请附可复现信息，并**先脱敏**再附日志片段。

**依据 / 操作**

- 缺陷反馈请包含：版本与 build（`app-version-footer`）、系统版本与架构（NFR-02 矩阵中的哪一格）、运行形态（安装版/便携版）与是否提权、复现步骤、预期与实际结果、相关错误码（界面与日志均可查，错误文案遵循「发生了什么 + 影响 + 建议动作 + 错误码」结构，见 `docs/PRD.md` FR-13 规则 4、NFR-05）。
- 日志片段请先确认已脱敏（用户名替换为 `%USER%`、敏感参数值为 `***`，见 Q-19）；`.reg` 备份文件含完整注册表内容，**不要**直接附到公开反馈中。
- 功能请求请说明使用场景与期望结果；新增需求会被登记优先级与里程碑，避免在迭代中无序追加（`docs/RISKS.md` R-11、`docs/ROADMAP.md` 第 5 节）。
- **安全漏洞请勿公开提交 issue**：按 `.github/CONTRIBUTING.md` §11 的渠道私下联系维护者，并在修复发布前不公开细节。
- 本仓库当前处于 **M1 首批落码**（已有工作区与 core 基座源码，无可执行产物），功能请求的实现时机会落在 M1~M6 的对应里程碑（`docs/ROADMAP.md` 第 3 节）。

**相关文档**：[`.github/CONTRIBUTING.md`](../.github/CONTRIBUTING.md)、`docs/ROADMAP.md`。

---

## J. 联网、安装与升级

### Q-26 本工具会联网或上传数据吗？

**简明结论**：**不会**。程序完全离线运行：不采集遥测、不上传软件清单或使用数据、不做运行时下载，自身也不监听任何网络端口；唯一的对外动作是**由你主动触发**的浏览器跳转（Ctrl+W 打开官网、Ctrl+G Google 搜索），且可在偏好设置中彻底禁用。

**依据 / 操作**

- **无遥测**：`config.json` 的 `telemetry.enabled` 恒为 `false`，界面不提供开启入口（NFR-08、`docs/DATA-MODEL.md` §2.9）。
- **无运行时下载**：程序不动态下载并执行代码，构建脚本亦禁止网络访问（NFR-08、`docs/ARCHITECTURE.md` §15.4）。
- **无网络监听**：单实例互斥与命令行参数转发走本机**命名管道**，不监听 TCP/UDP 端口、不发起出站连接（`docs/PRD.md` FR-14 规则 4；`docs/ARCHITECTURE.md` §4.2 `src/single_instance.rs`、§10.1）。
- **唯一对外动作**：Ctrl+W（官网）与 Ctrl+G（Google 搜索）通过系统默认浏览器打开外部 URL，仅允许 `http/https`，非 `http/https` 会被拦截并记 Warn；在偏好设置关闭 `network.browser_jumps_enabled` 后两者提示「已在设置中禁用」（`docs/PRD.md` FR-03 规则 4、5；`docs/USER-GUIDE.md` [3.3 查看软件信息与快捷跳转](USER-GUIDE.md#33-查看软件信息与快捷跳转)、[4.1 完全本地，无遥测](USER-GUIDE.md#41-完全本地无遥测)）。
- **数据边界**：全部数据只落在本机数据根（安装模式 `%LOCALAPPDATA%\rust-uninstaller\`，便携模式 `<exe_dir>\data\`），没有任何上传路径（NFR-08、`docs/DATA-MODEL.md` §7、`docs/USER-GUIDE.md` [2.3 数据与配置位置](USER-GUIDE.md#23-数据与配置位置)）。
- **对「联网」的常见误解**：SmartScreen 提示与杀毒软件拦截来自操作系统或安全软件自身，不是本工具在联网（见 Q-24）。

**相关文档**：`docs/USER-GUIDE.md` [4.1 完全本地，无遥测](USER-GUIDE.md#41-完全本地无遥测)、`docs/PRD.md` NFR-08、`docs/ARCHITECTURE.md` §15.4；日志与导出的脱敏见 Q-19。

### Q-27 如何安装、升级或使用便携包？

**简明结论**：两种形态二选一——**标准安装版**用安装包安装（安装到 `Program Files`，启动即请求管理员权限）；**便携版**是解压即用的 zip（含 `portable.flag` 与 `README.txt`，以最小权限运行、数据全在旁边的 `data\`）。升级用新版本产物替换即可，安装版的配置与数据不在安装目录内，不会被覆盖。

**依据 / 操作**

- **标准安装版**：安装包由 Inno Setup 脚本（`installer/installer.iss`）生成，安装后提供开始菜单/桌面快捷方式、Windows「应用/功能」卸载入口，并在程序目录生成 `RemoveService.cmd`；应用清单声明 `requireAdministrator`（`docs/ARCHITECTURE.md` §12、§6.6；`docs/PRD.md` FR-13 规则 1）。步骤见 `docs/USER-GUIDE.md` [2.1 标准安装版](USER-GUIDE.md#21-标准安装版)。
- **便携版**：zip 解压即用，含可执行文件、`portable.flag` 与 `README.txt`；数据全部在程序旁 `data\` 且全用相对路径（换盘符后偏好保留，AC-12-2）；**不要删除 `portable.flag`**，否则程序会按安装模式运行并尝试写入 `%APPDATA%`；不写系统注册表、不装服务、不注册右键扩展（`docs/PRD.md` FR-12 规则 1、2；AC-12-1~AC-12-3）。步骤见 `docs/USER-GUIDE.md` [2.2 便携版](USER-GUIDE.md#22-便携版)。
- **升级**：用新版本产物替换——安装版重新运行新安装包覆盖安装（配置与数据位于 `%APPDATA%\rust-uninstaller` 与 `%LOCALAPPDATA%\rust-uninstaller`，不在安装目录内，不会被搬移或清除）；便携版替换程序目录中的可执行文件并保留 `data\` 目录。跨版本兼容细节以发布说明为准（`docs/USER-GUIDE.md` [2.1](USER-GUIDE.md#21-标准安装版)「升级」段）。
- **支持范围**：Windows 11 / 10 / 8.1 / 8 / 7（SP1），x86 与 x64；Win7 的差异（无 Store 分组、ETW 退化为 `NT Kernel Logger` 独占会话、启动项禁用由本工具托管）见 `docs/USER-GUIDE.md` [1. 系统要求与兼容性](USER-GUIDE.md#1-系统要求与兼容性)；**不支持** macOS、Linux、Windows XP 与 Vista（NFR-02、Q-17）。
- **现状**：本仓库当前为**文档基线**，尚无安装包与便携压缩包产物；打包随 M5、GA 发布随 M6 落地（`docs/ROADMAP.md` 第 3 节）。
- **卸载本工具本身**：见 Q-23。

**相关文档**：`docs/USER-GUIDE.md` [2.1 标准安装版](USER-GUIDE.md#21-标准安装版)、[2.2 便携版](USER-GUIDE.md#22-便携版)、[2.3 数据与配置位置](USER-GUIDE.md#23-数据与配置位置)；`docs/ARCHITECTURE.md` §12；便携限制见 Q-13、Q-16。

---

## 参考文档

- [`docs/PRD.md`](PRD.md)：需求与验收标准（FR-01~FR-14、NFR-01~NFR-08）。
- [`docs/ARCHITECTURE.md`](ARCHITECTURE.md)：技术方案（§6 API 映射、§9 关键子系统、§14 复核发现、§15 实施基线）。
- [`docs/RISKS.md`](RISKS.md)：风险登记册 R-01~R-13 与复核机制。
- [`docs/DATA-MODEL.md`](DATA-MODEL.md)：数据模型、存储路径、脱敏规则。
- [`docs/UI-UX-SPEC.md`](UI-UX-SPEC.md)：界面与交互规范（状态矩阵、确认阶梯、文案风格）。
- [`docs/USER-GUIDE.md`](USER-GUIDE.md)：安装、配置与使用指南。
- [`docs/ROADMAP.md`](ROADMAP.md)：里程碑与裁剪策略。
- [`docs/QA-PLAN.md`](QA-PLAN.md)：测试与质量保证方案（含需求-测试追踪矩阵）。

---

<div align="right">

`V0.1.0· build 2612301639`

</div>
