# 界面与交互规范（UI/UX Spec）

| 文档信息 | 内容 |
| --- | --- |
| 文档路径 | `docs/UI-UX-SPEC.md` |
| 产品版本 | `0.1.0` |
| 版本展示 | `V0.1.0· build 2612301639` |
| 文档状态 | 基线已确认，待开发实施（M0 文档基线已交付；M1 首批落码进行中，见 `docs/STATE.md`） |
| 责任人 | 高见远（架构师） |
| 需求来源 | `docs/PRD.md`（FR-01~FR-14、NFR-01~NFR-08） |
| 关联文档 | `docs/ARCHITECTURE.md`、`docs/DATA-MODEL.md` |
| 技术前提 | `egui` / `eframe` 立即模式界面；无 WebView、无 CSS；本规范的视觉数值以「设计 token + 常量表」方式落到 `ui/theme` 模块 |

**变更记录**

| 日期 | 版本 | 变更人 | 说明 |
| --- | --- | --- | --- |
| 2026-12-30 | v0.1.0 | 高见远 | 初版：信息架构、窗口与组件布局、对话框与流程、状态与反馈、快捷键全表、视觉 token、多语言、无障碍、语义化 id 清单、验收清单 |
| 2026-12-30 | v0.1.0 | 高见远 | 依 `docs/QA-PLAN.md` 审计修正：§10 `app-version-footer` 依据改为 NFR-05、NFR-06（页脚版本 id 与详情字段 `app-version` 不得同 id）；§8.1 补「缺失翻译键回退简中并记 Debug、非法枚举值回退 `zh-CN` 并记 Warn」；§13 补 NFR-02/NFR-03/NFR-07 三条落点；§4.9 与 §5.1 补「托盘不可用」降级态（对应 `docs/ARCHITECTURE.md` §15.5 能力探测） |
| 2026-12-30 | v0.1.0 | 高见远 | 新增「目录」（按 §1~§13 与二级章节生成锚点链接）；未改动任何界面规范、语义 id 与验收条目 |
| 2026-12-30 | v0.1.0 | 高见远 | **按 D5（Q-11 方案 A）与 D6（便携零例外）改写权限交互**：§4.10 触发条件限定为 asInvoker 形态（便携版 / 非管理员组成员 / 策略禁止提权）并注明标准安装版拒绝 UAC 时 Windows 不创建进程（无界面、无只读降级）；§4.10 便携提示删除「对该操作单独提权」；§5.1 只读态行、§13 权限验收行同步；§5.2 等级 3 触发条件改为 `critical && !locked`（与 `docs/ARCHITECTURE.md` §8.1、`docs/DATA-MODEL.md` §3.4 一致） |

## 目录

- [1. 信息架构](#1-信息架构)
  - [1.1 主视图（2 个）](#11-主视图2-个)
  - [1.2 菜单结构（顶部菜单栏，可隐藏）](#12-菜单结构顶部菜单栏可隐藏)
  - [1.3 工具栏分层](#13-工具栏分层)
- [2. 窗口布局（Uninstaller 主视图）](#2-窗口布局uninstaller-主视图)
- [3. 视图规范](#3-视图规范)
  - [3.1 Uninstaller 主视图要点](#31-uninstaller-主视图要点)
  - [3.2 Startup 视图](#32-startup-视图)
- [4. 对话框与流程](#4-对话框与流程)
  - [4.1 uninstall-wizard（卸载向导，模态）](#41-uninstall-wizard卸载向导模态)
  - [4.2 force-removal-dialog](#42-force-removal-dialog)
  - [4.3 导出流程（export-dialog）](#43-导出流程export-dialog)
  - [4.4 pending-delete-panel](#44-pending-delete-panel)
  - [4.5 batch-action-bar / batch-progress](#45-batch-action-bar--batch-progress)
  - [4.6 trace-install-dialog](#46-trace-install-dialog)
  - [4.7 log-viewer](#47-log-viewer)
  - [4.8 preferences-dialog](#48-preferences-dialog)
  - [4.9 tray-menu](#49-tray-menu)
  - [4.10 首次权限不足引导（startup-elevation-flow + permission-banner）](#410-首次权限不足引导startup-elevation-flow--permission-banner)
- [5. 交互状态与反馈](#5-交互状态与反馈)
  - [5.1 全局状态矩阵](#51-全局状态矩阵)
  - [5.2 危险操作二次确认阶梯](#52-危险操作二次确认阶梯)
  - [5.3 进度与取消](#53-进度与取消)
  - [5.4 反馈与错误提示](#54-反馈与错误提示)
- [6. 快捷键全表（与 PRD NFR-05 对齐）](#6-快捷键全表与-prd-nfr-05-对齐)
- [7. 视觉规范](#7-视觉规范)
  - [7.1 主题与色板 token](#71-主题与色板-token)
  - [7.2 字体与字号阶梯](#72-字体与字号阶梯)
  - [7.3 间距与圆角](#73-间距与圆角)
  - [7.4 图标规范](#74-图标规范)
  - [7.5 列表密度](#75-列表密度)
- [8. 多语言规范](#8-多语言规范)
  - [8.1 语言优先级与回退](#81-语言优先级与回退)
  - [8.2 台湾用语术语表（繁中必须遵守，AC-09-2）](#82-台湾用语术语表繁中必须遵守ac-09-2)
  - [8.3 文案风格](#83-文案风格)
  - [8.4 本地化格式](#84-本地化格式)
- [9. 无障碍](#9-无障碍)
- [10. 语义化 kebab-case id 全清单](#10-语义化-kebab-case-id-全清单)
- [11. UI 状态与数据模型映射](#11-ui-状态与数据模型映射)
- [12. 关键界面验收清单（映射 PRD 验收标准）](#12-关键界面验收清单映射-prd-验收标准)
- [13. 与其他文档的一致性说明](#13-与其他文档的一致性说明)

---

---

## 1. 信息架构

### 1.1 主视图（2 个）

| 视图 | 内容 | 切换方式 |
| --- | --- | --- |
| Uninstaller | 四分组应用列表 + 详情面板 + 卸载/强制删除/批量 | 启动默认视图；`Ctrl+Tab` |
| Startup | 启动项列表 + 详情面板 + 启停/删除/新增 | `Ctrl+Tab`；CLI `/startup` 直接进入 |

### 1.2 菜单结构（顶部菜单栏，可隐藏）

| 菜单 | 项 | 快捷键 | 说明 |
| --- | --- | --- | --- |
| 文件 | 刷新列表 | F5 | 全量重扫（PRD NFR-05） |
| 文件 | 导出当前列表为 HTML | Ctrl+S | `export-dialog`（Uninstaller / Startup 均可用） |
| 文件 | 保存日志文件 | — | 由 `log-viewer` 提供 |
| 文件 | 退出 | — | — |
| 操作 | 卸载所选（Enter） | Enter | 走 `uninstall-wizard`；`forced_only` 项自动改走 `force-removal-dialog` |
| 操作 | 强制删除所选 | Shift+Del | `force-removal-dialog` |
| 操作 | 批量卸载 / 批量强制删除 / 批量移除条目 | — | 置灰条件：未多选、或（批量卸载且所选不含 Store 项） |
| 操作 | Install & Trace… | — | 便携模式禁用并显示原因（FR-12 规则 2） |
| 视图 | 切换 Uninstaller / Startup | Ctrl+Tab | — |
| 视图 | 显示次级工具栏 | — | 对应 `AppConfig.show_secondary_toolbar` |
| 视图 | 工具栏位置（上 / 下 / 侧） | — | 对应 `AppConfig.toolbar_position`（FR-09 规则 4） |
| 工具 | 偏好设置 | F9 | `preferences-dialog` |
| 工具 | 延迟删除队列… | — | 打开 `pending-delete-panel`（非模态面板） |
| 工具 | 任务计划程序 | — | 系统工具入口（FR-14 规则 2） |
| 帮助 | 帮助 | F1 | 打开帮助视图（含快捷键表、支持矩阵、合规声明） |
| 帮助 | 关于 | — | 展示 `V0.1.0· build 2612301639`、许可、clean-room 声明 |

### 1.3 工具栏分层

- **主工具栏（`toolbar-container`）**：承载 `search-box` + 排序/筛选入口 + 主动作按钮（卸载、强制删除、刷新、偏好）。位置三选一（上/下/侧），由 `toolbar_position` 持久化。
- **次级工具栏（`app-list-toolbar`）**：`filter-bar` + 批量入口 + 导出。可整体隐藏（`show_secondary_toolbar`）。
- 位置变更后布局**不得溢出**（AC-09-4）：侧置时按钮改为图标按钮并保留 tooltip 与无障碍名；窄窗口（<960px）自动回落为「上」并保持配置值不被偷偷改写（仅视觉回落，状态栏提示）。

---

## 2. 窗口布局（Uninstaller 主视图）

```text
┌─ app-shell ────────────────────────────────────────────────────────────────────────────────┐
│ 文件  操作  视图  工具  帮助                                             [_]  [□]  [X]      │  ← 菜单栏（可隐藏）
├─ permission-banner（仅权限受限时出现，含「以管理员身份重新启动」按钮）──────────────────────┤
├─ toolbar-container（上） ─────────────────────────────────────────────────────────────────┤
│ [search-box: 搜索名称 / 发布者 / 路径              ]  [筛选 v] [排序 v] (卸载) (强制删除) (刷新)│
├─ filter-bar / app-list-toolbar（次级，可隐藏）────────────────────────────────────────────┤
│ [全部] [Traced] [最近安装]                      已选 2 项：批量卸载 · 批量强制删除 · 移除条目 · 导出│
├──────────────────────────────────────────────────────────────┬─────────────────────────────┤
│ app-list  （虚拟滚动；行高 40px）                             │ app-detail-panel            │
│  sort-header:  Program Name ▲   Size   Installed On  Traced   │  名称（ellipsized 2 行）     │
│  ─────────────────────────────────────────────────────────── │  app-version   1.2.3        │
│  ▸ Example Studio 2026    256 MB  2026-12-01   ✓              │  发布者   Example Corp      │
│  ▸ Contoso Notes          —       —            ·              │  安装路径 C:\Program Files\…│
│  ▸ …（每行：图标 16/32px + 名称 + 大小 + 日期 + Traced 标记）  │  安装日期 / 更新日期         │
│                                                               │  大小 256 MB（估算）         │
│                                                               │  分组 Apps                   │
│                                                               │  app-source-key             │
│                                                               │  HKLM\...\Uninstall\…       │
│                                                               │  Traced 状态 / 最近安装       │
│                                                               │  卸载命令（脱敏预览）         │
│                                                               │  [注册表] [目录] [官网] [搜索]│
├──────────────────────────────────────────────────────────────┴─────────────────────────────┤
│ group-switcher:  [ Apps (128) ] [ System (42) ] [ Hidden (7) ] [ Microsoft Store Apps (23) ] │
├────────────────────────────────────────────────────────────────────────────────────────────┤
│ status bar: 共 200 项 · 已选 2 项 · 合计 12.4 GB · 估算 18 项        V0.1.0· build 2612301639│
├────────────────────────────────────────────────────────────────────────────────────────────┤
│ portable-status-bar（仅便携模式）: 便携模式 · 数据目录 <exe>\data · 不写入系统注册表        │
└────────────────────────────────────────────────────────────────────────────────────────────┘
```

**组件树与语义化 id**

| 元素 | id | 说明 |
| --- | --- | --- |
| 主窗口根容器 | `app-shell` | 承载菜单、工具栏、列表、状态栏；焦点环与快捷键作用域根 |
| 搜索框 | `search-box` | 即时过滤（≤100ms，AC-02-1），Esc 清空 |
| 筛选栏 | `filter-bar` | 全部 / Traced / 最近安装 |
| 排序头 | `sort-header` | 名称 / 大小 / 安装日期，点击切换升降序；列宽可拖拽并持久化（AC-02-3） |
| 列表 | `app-list` | 虚拟滚动，多选（Ctrl 点选、Shift+方向键、Ctrl+A） |
| 列表次级工具栏 | `app-list-toolbar` | 批量入口与导出 |
| 详情面板 | `app-detail-panel` | 固定右侧，宽度可拖拽（`window.detail_panel_px`） |
| 版本字段 | `app-version` | 选中**应用**的版本号（PRD FR-03） |
| 来源键字段 | `app-source-key` | 主卸载键路径 + 「复制来源键」动作（PRD FR-03 异常分支） |
| 分组切换 | `group-switcher` | 底部四组；Win7 不渲染 Store 组（FR-01 异常分支） |
| 顶部工具栏容器 | `toolbar-container` | 位置可调（上/下/侧） |
| 权限横幅 | `permission-banner` | 只读模式/权限不足/提权被拒时展示 |
| 便携状态条 | `portable-status-bar` | 便携模式与只读目录提示 |
| 状态栏页脚版本 | `app-version-footer` | 展示本产品版本与 build：`V0.1.0· build 2612301639`（与 `app-version` 区分，避免同 id 冲突） |

**列表列规范（`app-list`）**

| 列 | 宽度（默认） | 排序 | 内容规则 |
| --- | --- | --- | --- |
| Program Name | 320px | ✓ | 图标 16px（24px 在 125% DPI 下按缩放取整）+ 名称，超长省略并 tooltip 全名；`Hidden` 项加锁形图标 | 
| Size | 110px | ✓ | 人类可读大小；`size_is_estimated` 时前缀 `≈`；不可用时显示 `—` |
| Installed On | 130px | ✓ | 本地化日期（`YYYY-MM-DD`），缺失 `—`；最近安装项加高亮标记（非 emoji，图形 + `recent_install` 文本标签） |
| Traced | 72px | — | 有追踪数据时显示实心标记，否则 `·`；tooltip 指向追踪会话 |

- 行高：默认 40px（`ui.row_height`，最小 32、最大 56，列表密度：宽松/标准/紧凑三档由行高映射）。
- 选中行：主色 12% 叠加 + 左侧 2px 主色竖条；多选时状态栏显示「已选 N 项」。
- 键盘焦点：当前行显示 2px 焦点环（与选中态可区分）；焦点移动触发 `app-detail-panel` 更新（单选）。

---

## 3. 视图规范

### 3.1 Uninstaller 主视图要点

| 交互 | 规范 | 依据 |
| --- | --- | --- |
| 搜索 | 输入即过滤（无需回车），匹配名称/发布者/安装路径，子序列匹配；无结果显示空状态与「清空搜索」按钮（`search-box` 内清除按钮 + 空状态按钮同一动作）；输入 >256 字符截断并提示 | FR-02 规则 1、2；AC-02-1/AC-02-2 |
| 清空 | Esc 清空搜索框并恢复当前分组完整列表；已有对话框打开时 Esc 优先关闭对话框 | FR-02 规则 2；NFR-05 |
| 排序 | 点击 `sort-header` 列切换升降序；记忆到 `AppConfig.sorting`，重启保持 | FR-02 规则 3；AC-02-3 |
| 筛选 | `filter-bar` 三个互不冲突的开关：全部（默认）、Traced、最近安装 | FR-02 规则 4 |
| 多选 | Ctrl 点选不连续项；Shift+方向键连续选择；Ctrl+A 全选当前分组；选中数在状态栏与 `batch-action-bar` 一致（AC-07-1） | FR-07 规则 1；AC-07-1 |
| 详情 | 单选时展示全部字段；多选时展示「已选 N 项」汇总（合计大小、分组分布、Traced 数） | FR-03 规则 1 |
| 跳转 | Ctrl+R 注册表（`regedit.exe` + 引号键路径，失败降级为复制来源键）、Ctrl+E 目录（`explorer.exe /select,`）、Ctrl+W 官网（仅 `http/https`，否则拦截并 Warn）、Ctrl+G Google 搜索（默认浏览器） | FR-03 规则 2~6；AC-03-1/AC-03-2 |
| 分组切换 | `group-switcher` 四组带计数；计数 = 该组去重后条目数（AC-01-2）；切换保留搜索词与排序 | FR-01 规则 1 |
| 上下文菜单 | 右键行：卸载 / 强制删除 / 移除条目（仅多选时）/ 跳转四项 / 复制名称 / 复制来源键 / 导出所选 | FR-03、FR-07 |
| 空态 | 分组为空时显示「该分组暂无条目」+ 刷新按钮；Store 组在 Win7 不显示 | FR-01 异常分支 |

### 3.2 Startup 视图

```text
┌─ app-shell（Startup 视图）──────────────────────────────────────────────────────────────┐
│ 菜单栏（同上）                                                                           │
├─ toolbar-container：search-box + startup-action-bar（启用 / 禁用 / 删除 / 新增）           │
├───────────────────────────────────────────────┬──────────────────────────────────────────┤
│ startup-list                                    │ startup-detail-panel                     │
│  Name | Publisher | Command | Source | Enabled  │ 名称 / 发布者 / 完整命令行（可复制）      │
│  ▸ ExampleUpdater   Example Corp  "…\updater.exe" Scheduled Task  已禁用                  │
│  ▸ …                                            │ 来源 / 作用范围 / 触发条件 / 启用机制     │
│                                                 │ 状态：已禁用（由任务计划程序控制）        │
├───────────────────────────────────────────────┴──────────────────────────────────────────┤
│ 状态栏：共 N 项 · 已选 M 项 · 已禁用 K 项                        V0.1.0· build 2612301639 │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

| 交互 | 规范 | 依据 |
| --- | --- | --- |
| 来源筛选 | `filter-bar` 在 Startup 视图复用：全部 / Run 键 / 启动文件夹 / 任务计划 / UWP（UWP 不可用时该选项禁用并提示） | FR-11 规则 1 |
| 启用/禁用 | 选中一项或多项后点击 `startup-action-bar`；行内 Enabled 列即时更新；禁用机制在详情面板显示（Win8+ 为系统级 `StartupApproved`，Win7 为「由本工具托管」并显式说明） | FR-11 规则 3；AC-11-1 |
| 删除 | Shift+Del 或按钮 → 二次确认（含来源键与影响说明） | FR-11 异常分支；AC-11-4 |
| 新增 | 工具栏「新增」→ 对话框选择来源（Run 键当前用户/所有用户、启动文件夹）与名称/命令；保存后刷新可见 | AC-11-2 |
| 跳转 | Ctrl+R 跳来源（注册表/文件夹/任务计划程序）、Ctrl+E 打开所在目录（注册表项则打开 regedit 到该键） | FR-11 规则 4；AC-11-3 |
| 导出 | Ctrl+S → `export-dialog`（模块固定为 Startup 列表） | FR-11 规则 4 |
| 受限项 | 无权限读写的 HKLM/系统任务：`limited_access` 行为灰底 + 锁标记，操作按钮禁用并 tooltip 说明需提权 | FR-11 异常分支 |

---

## 4. 对话框与流程

### 4.1 `uninstall-wizard`（卸载向导，模态）

步骤条（`wizard-progress` 内嵌）：

```text
① 确认目标 → ② 进程检测 → ③ 运行卸载器 → ④ 残留扫描 → ⑤ 复核清理 → ⑥ 完成
```

| 步骤 | 界面元素 | 交互与规则 |
| --- | --- | --- |
| ① 确认目标 | 应用名、版本、发布者、安装路径、大小 | 「继续 / 取消」；`Hidden` 分组条目额外红色警示（NFR-04：Hidden 分组卸载需二次确认）；`forced_only` 条目跳转 §4.2 |
| ② 进程检测 | 占用进程表（名称、PID、路径）+ 「终止并继续 / 跳过相关项 / 取消」 | 由 RestartManager 结果生成；系统保护进程不可终止（按钮禁用 + 说明） |
| ③ 运行卸载器 | `wizard-progress` 进度条 + 已运行时长 + 剩余倒计时（默认 600s，可配置） | 超时弹窗三选项：**继续等待 / 终止卸载器 / 转为强制删除**（AC-04-2）；无卸载命令时本步自动跳过并提示 |
| ④ 残留扫描 | 进度条（分「追踪数据 / 启发式」两阶段）+ 可取消 | 运行时禁用「下一步」；扫描结束自动进入 ⑤ |
| ⑤ 复核清理 | `wizard-review-tree` + 汇总条 + 「导出 XML」+「清理所选」 | 默认仅勾选 `safe`（AC-05-2）；`critical` 勾选触发二次确认；导出 XML 见 §4.3 |
| ⑥ 完成 | 结果摘要（成功 / 失败 / 跳过 / 需重启） + 「查看日志」+「完成」 | 存在延迟删除项时显示 `pending-delete-panel` 的行内版与「Reboot now」（§4.4） |

**`wizard-review-tree` 结构**

```text
┌ 复核清理 ─ 应用：Example Studio 2026 ────────────────────────────────────────┐
│ [✓] File System (34 items, 1.2 GB)                                          │
│   [✓] Traced · C:\Program Files\Example Studio\cache         safe    1.0 MB  │
│   [ ] Caution · C:\ProgramData\Example\shared                 caution  —     │
│   [ ] (锁定) C:\Windows\System32\example_vcruntime.dll        critical —     │ ← risk-badge
│ [✓] Registry (12 items)                                                      │
│   [✓] HKLM\SOFTWARE\Example\Settings                          safe     —     │
│ [ ] Services & Drivers (1 item)                                              │
│   [ ] ExampleUpdaterSvc                                        critical —     │
│ [ ] COM & Shell Extensions (0 items)                                         │
│ 汇总：共 47 项 · 已选 35 项 · 预计释放 1.21 GB（其中 3 项大小未知）             │
│ [全选 safe] [全不选] [导出 XML…] [查看追踪来源]              [取消] [清理所选] │
└──────────────────────────────────────────────────────────────────────────────┘
```

- 分组标题格式：`File System (N items)` / `Registry (N items)`，其余分组同构（PRD FR-04 规则 4）。
- 每项展示：`risk-badge`（颜色 + 文本，不依赖颜色单独传达）、来源（traced/heuristic）、路径或键、大小、勾选框；`locked` 项勾选框禁用并带锁定图标与 tooltip。
- 「全选 safe」只选择当前 `safe && !locked` 项；已勾选的 `caution`/`critical` 项不因该操作改变。
- 勾选 `caution` → 确认框「该项为谨慎等级，可能影响其他软件」；勾选 `critical` → 确认框展示影响说明并要求**输入应用名**（`cleanup.confirm_critical_typing=true` 时）。
- 取消勾选项在日志中记 `skipped-by-user`（AC-04-1、AC-05-4）。

### 4.2 `force-removal-dialog`

结构同 `wizard-review-tree`，但：无步骤 ②③（不执行任何 `UninstallString`，AC-06-1）；分组默认展开 `Services & Drivers`、`COM & Shell Extensions`、`File Associations`、`Shortcuts`、`Scheduled Tasks`（AC-06-2）；进入前二次确认「将跳过软件自带卸载程序，直接删除所选内容」。服务项展示 `service_original_state`（原启动类型、运行状态、依赖项）与影响提示。unpin 动作在执行队列最前（AC-06-3），日志可见。

### 4.3 导出流程（`export-dialog`）

| 控件 | 规范 |
| --- | --- |
| 导出类型 | 「列表报告（HTML）」「复核清单（XML）」「列表数据（CSV）」；当前上下文不可用的类型禁用并说明原因 |
| 范围 | 当前视图（Uninstaller 当前分组 / Startup / 当前复核清单） |
| 路径 | 默认 `exports\<module>-<yyyyMMdd-HHmmss>.<ext>`；「浏览…」选择目录；不可写或磁盘满 → 就地错误提示（含路径与错误码），不关闭对话框（FR-08 异常分支） |
| 提示 | 底部固定提示：「导出文件包含本机软件清单信息，请谨慎分享」（R-12）；「HTML 报告不含卸载命令明文」 |
| 结果 | 成功后显示路径 + 「打开所在目录」；失败显示原因与建议 |

### 4.4 `pending-delete-panel`

- 展示内容：待处理条目（路径/键、大小、首次失败时间、错误码人话描述、尝试次数）、状态（排队 / 重启后完成 / 已完成 / 失败）。
- 操作：`Reboot now`（调用系统重启提示，需二次确认，不强制重启）、「重试」（立即再试一次）、「打开所在目录」、「打开日志」、「移除条目」（仅已完成的）。
- 说明区固定文案：「以下项目需重启后完成删除；重启后本程序会自动复核并在下次启动时显示结果」（§9.3 兜底与回执）。
- 便携模式无 `PendingDeleteCleanup` 计划任务权限时，提示将以登录后本程序执行；不承诺重启即完成。

### 4.5 `batch-action-bar` / `batch-progress`

| 批量操作 | 可用条件 | 确认文案要点 |
| --- | --- | --- |
| Batch Uninstall | 所选全部为 `Store` 分组 | 仅对 Microsoft Store Apps 开放（PRD FR-07 规则 2）；含非 Store 项时该按钮禁用并说明 |
| Batch Force Removal | 所选 ≥1 | 「将合并 N 个目标的残留清单供一次复核；不会调用各自卸载程序」 |
| Batch Remove Entries | 所选 ≥1 | 「仅从列表中移除所选条目，**不会删除磁盘文件或注册表**」（粗体，AC-07-3） |

- `batch-progress`：`已完成 x / 总数 N` + 当前目标名 + 取消按钮；失败项汇总在结束时列出（并可导出日志）。
- 批量执行严格串行（ADR-009）；取消后「当前目标完成后停止」，已完成部分保留日志（AC-07-4）。
- 批量强制删除进入单一合并去重复核清单（AC-07-2）。

### 4.6 `trace-install-dialog`

| 元素 | 规范 |
| --- | --- |
| 安装程序路径 | 文本框 + 「浏览…」；必填（缺失时报错不启动） |
| 安装日志（可选） | 对应 `/install_log`，仅作归属参考 |
| 状态区 | 追踪会话 ID、提供者（ETW 现代 / NT Kernel Logger）、是否降级、已记录事件数、当前进程树 |
| 降级提示 | 降级原因逐条列出（字段不完整 / 会话被占用 / 策略禁用），并显示「追踪可能不完整」 |
| 入口限制 | 便携模式禁用并说明（FR-12 规则 2）；未安装追踪服务时提示（见 `docs/ARCHITECTURE.md` §14 F-04） |
| 操作 | 「开始安装并追踪」/「停止追踪」/「取消」；结束后显示「已关联到 <应用名>，Traced 标记已更新」 |

### 4.7 `log-viewer`

- 顶部固定信息：`V0.1.0· build 2612301639`、系统版本与架构、运行模式、是否提权、能力降级清单。
- 列表列：`序号 / 时间 / 操作 / 目标 / 结果 / 错误码 / 说明`；支持级别过滤（Error/Warn/Info/Debug）与关键字搜索。
- 操作：「保存日志文件…」、「打开日志目录」、「复制所选行」（复制内容已脱敏，§4.4 of DATA-MODEL）。
- 只读视图；行虚拟滚动；错误行以危险色图标 + 文本标识。

### 4.8 `preferences-dialog`

| 分组 | 控件 | 约束 |
| --- | --- | --- |
| 外观 | `theme-selector`（明色 / 暗色 / 跟随系统）、`language-selector`（简体中文 / 繁體中文 / English）、工具栏位置、显示次级工具栏、列表密度 | 立即生效并持久化（FR-09 规则 5）；语言枚举校验（回退简中 + Warn） |
| 操作 | 卸载器超时（60~3600 秒，默认 600）、`quarantine_files`、`backup_registry`、`confirm_critical_typing` | 输入越界时禁用保存并提示合法范围 |
| 扫描 | 是否包含 Store 分组、大小估算深度/条目上限、最近安装天数 | 变更后提示「下次刷新生效」 |
| 日志 | 级别（Error/Warn/Info/Debug）、保留会话数 | 立即生效（AC-08-4） |
| 排除列表 | 路径 / 发布者 / 键模式三张列表（增删） | 命中项 `locked`，不可默认勾选（AC-05-3）；不可解除内置白名单 |
| 网络 | 允许浏览器跳转（Ctrl+W / Ctrl+G） | 关闭后快捷键提示「已在设置中禁用」 |
| 追踪 | 启用追踪、优先驱动增强（驱动不可用时禁用并说明）、保留会话数 | 便携模式整体禁用并说明 |
| 关于 | 版本、build、许可、合规声明 | 只读 |

### 4.9 `tray-menu`

- 项：打开主窗口 / Install & Trace… / Startup Manager / 退出。
- 便携模式：「Install & Trace」禁用并附原因；不创建右键扩展入口。
- 关闭主窗口行为：最小化到托盘（可在偏好设置中改为直接退出）；首次最小化时提示一次。
- 托盘不可用（`capabilities.tray_available == false`，Win7 待 M4 实机验证或 Shell 通知区不可用，见 §5.1「托盘不可用」行）：不创建托盘图标、不提供 `tray-menu`；偏好设置中的「最小化到托盘」选项禁用并给出原因，关闭主窗口即退出，其余功能不受影响（`docs/RISKS.md` R-13）。

### 4.10 首次权限不足引导（`startup-elevation-flow` + `permission-banner`）

```text
┌ permission-banner ───────────────────────────────────────────────────────────────┐
│ 当前以只读模式运行（未获得管理员权限）：卸载、清理与启动项修改已禁用。            │
│ 需要提权的原因：<具体操作，如「写入 HKLM 或删除 Program Files 下的文件」>          │
│                                          [ 以管理员身份重新启动 ]  [ 查看支持矩阵 ]│
└──────────────────────────────────────────────────────────────────────────────────┘
```

- 触发条件：**`asInvoker` 形态**且 `capabilities.elevated == false`——即便携版、非管理员组成员登录、组策略禁止提权三种情形（由 `GetTokenInformation(TokenElevation)` 与 `CheckTokenMembership` 判定，见 `docs/ARCHITECTURE.md` §6.6）。**标准安装版**（`requireAdministrator`）在用户拒绝 UAC 时 Windows **不创建进程**，不会出现本横幅；「以管理员身份重新启动」被拒（`ERROR_CANCELLED` 0x800704C7）只保留横幅追加原因、不弹模态、不循环提权（**D5 = Q-11 方案 A**）。
- 只读能力保持可用：浏览、搜索、排序、详情跳转（注册表跳转除外）、HTML 导出（AC-13-2）。
- 「以管理员身份重新启动」失败（策略禁止/再次拒绝）→ 横幅追加一行原因，不弹模态、不循环提权。
- **便携模式零例外（D6）**：受限操作不提供任何提权入口，动作按钮禁用并在 tooltip / 横幅中提示「该操作需要管理员权限，请改用标准安装版」，并说明两者差异（FR-12 规则 2、FR-13 规则 2）；便携版主进程与任何子进程均不写 `HKCU`/`HKLM`、系统服务与计划任务。

---

## 5. 交互状态与反馈

### 5.1 全局状态矩阵

| 状态 | 触发 | 界面表现 | 退出条件 |
| --- | --- | --- | --- |
| 加载中（首次） | 启动后缓存未就绪 | 列表区骨架占位（3~5 行灰条）+ 状态栏「正在读取缓存…」；不阻塞窗口拖动；首次无缓存时允许期间显示扫描进度（阶段 A 分批回填，≤8s 内完成首屏，见 PRD NFR-01） | 缓存读取完成或超时 800ms |
| 扫描中 | F5 / 增量刷新 | 状态栏进度「扫描中… 已处理 N / M（阶段）」+ 可取消（Esc 不取消扫描，需点取消按钮）；列表已到条目可交互 | `ScanEvent::Finished` |
| 空态（无数据） | 分组无条目 | 居中图标 + 文案 + 「刷新列表」按钮 | 有数据 |
| 空态（搜索无结果） | 过滤后为空 | 「未找到匹配项」+「清空搜索」（Esc 等效） | 清空或改词 |
| 空态（不支持） | Win7 的 Store 组（不渲染） | 无（组不出现）；若通过 `/store_apps` 强制进入，则提示「当前系统不支持 Microsoft Store Apps」 | 关闭提示 |
| 降级态 | 来源受限 / 字段缺失 / ETW 降级 | 条目行尾信息图标 + tooltip；顶部窄条提示（可关闭，仅本次会话） | 手动关闭 |
| 只读态 | **asInvoker 形态**（便携版 / 非管理员组成员 / 策略禁止提权）且 `elevated == false`（标准安装版拒绝 UAC 时进程不被创建，无此状态，D5） | `permission-banner` 常驻；写操作按钮 disabled + tooltip 原因；便携模式下不显示提权入口，只提示改用标准安装版（D6） | 以管理员身份重新启动成功 |
| 便携只读目录 | 程序目录不可写 | `portable-status-bar` 显示「只读运行：设置变更不会保存」 | 换可写介质 |
| 错误态（页面级） | 缓存损坏 / 致命错误 | 居中错误面板：原因 + 错误码 + 「重建缓存」/「打开日志目录」 | 操作完成 |
| 渲染不可用（OpenGL < 2.0） | `glow` 上下文创建失败或版本不足（部分 RDP/无厂商驱动环境，见 `docs/RISKS.md` R-13） | **独立错误界面**（不进入主界面）：说明「系统图形驱动不支持 OpenGL 2.0」+ 三项建议（更新显卡驱动 / 改用本机会话 / 使用 CLI 参数）+ 「保存日志」；不得白屏或静默退出 | 关闭进程 |
| 删除中 | 清理执行 | `wizard-progress` 或 `batch-progress`；列表与窗口可响应；进度与当前项显示 | 任务结束/取消 |
| 需重启态 | 存在延迟删除项或驱动需重启 | `pending-delete-panel` 行内版 + 状态栏「N 项待重启完成」 | 重启并复核 |
| 托盘不可用 | `capabilities.tray_available == false`（Win7 待 M4 验证、Shell 通知区不可用，见 `docs/ARCHITECTURE.md` §15.5；`docs/RISKS.md` R-13） | 不创建托盘图标；偏好设置中「关闭窗口时最小化到托盘」被禁用并附原因；关闭主窗口即退出；主窗口功能（含 Install & Trace 入口）不受影响 | 环境具备托盘能力后下次启动 |

### 5.2 危险操作二次确认阶梯

| 等级 | 触发场景 | 确认形式 |
| --- | --- | --- |
| 1（一般） | 卸载 `Apps`/`System` 分组条目、删除单个启动项、导出文件覆盖 | 单按钮确认对话框（默认焦点在「取消」） |
| 2（谨慎） | 卸载 `Hidden` 分组、勾选 `caution` 项、批量强制删除、`Batch Remove Entries`、服务停止 | 确认对话框含影响说明 + 「我已了解风险」勾选后按钮可用 |
| 3（严格） | 勾选 `critical && !locked` 项、删除服务/驱动/系统级 COM、驱动需重启 | 对话框要求**输入应用名或服务名**精确匹配后按钮可用（`confirm_critical_typing` 关闭时降为等级 2） |
| 禁止 | 命中内置白名单（`locked`） | 不可勾选、不可执行，仅说明原因 |

- 所有确认对话框：Esc 等同「取消」；默认焦点在安全选项；不得因 Enter 误触确认（等级 2/3 的确认按钮不默认聚焦）。

### 5.3 进度与取消

- 长任务必须显示：进度（确定总数时百分比 + `x/y`，否则不确定态跑马灯）、预计剩余时间（有足够样本时）、取消按钮。
- 取消语义在 UI 明示：扫描 = 立即丢弃当前结果；卸载器等待 = 停止等待并保留进程（由用户决定是否终止）；清理 = 当前项完成后停止。
- 取消后**已完成动作摘要**必须可见（AC-04-4），并可在 `log-viewer` 查看。

### 5.4 反馈与错误提示

- 成功：轻量 toast（右下，3 秒自动消失，不抢焦点）。
- 失败：就地错误区（对话框内）+ 状态栏标记 + 日志；文案结构固定为 **「发生了什么 + 影响 + 建议动作 + 错误码（详情区）」**（PRD FR-13 规则 4、NFR-05）。
- 禁止：静默失败、无反馈的按钮禁用（禁用必须可查原因：tooltip 或 banner）、裸错误码作为主文案。

---

## 6. 快捷键全表（与 PRD NFR-05 对齐）

| 快捷键 | Uninstaller 视图 | Startup 视图 | 作用域与备注 |
| --- | --- | --- | --- |
| F1 | 帮助 | 帮助 | 全局 |
| F5 | 刷新应用列表（全量重扫） | 刷新启动项列表 | 全局；对话框打开时无效 |
| F9 | 偏好设置 | 偏好设置 | 全局 |
| Ctrl+Tab | 切到 Startup | 切回 Uninstaller | 全局；`search-box` 聚焦时仍生效（不插入制表符） |
| Ctrl+S | 导出当前列表 HTML | 导出启动项 HTML | 全局（`export-dialog`） |
| Enter | 卸载/修改所选应用 | 打开所选启动项的详细信息（等同聚焦详情面板） | 仅在列表或详情拥有焦点时生效；`search-box` 聚焦时不生效 |
| Shift+Del | 强制删除所选应用 | 删除所选启动项 | 仅在列表焦点有效；`search-box` 聚焦时等同「剪切文本」语义，不触发删除 |
| Ctrl+G | Google 搜索所选应用 | 不适用（置灰） | 列表焦点；无选中项时置灰 |
| Ctrl+R | 跳转注册表来源（失败降级为复制来源键） | 跳转启动项来源（注册表键 / 文件夹 / 任务计划程序） | 列表焦点 |
| Ctrl+E | 打开安装目录 | 打开所在目录 | 列表焦点 |
| Ctrl+W | 打开官网（仅 `http/https`） | 不适用（置灰） | 列表焦点；`network.browser_jumps_enabled=false` 时提示已禁用 |
| Esc | 清空搜索框 / 关闭当前对话框 | 同 | 优先级：对话框 > 搜索框清空 > 清除多选 |
| Ctrl+A | 全选当前分组 | 全选当前列表 | 列表焦点，`search-box` 聚焦时选文本 |
| 方向键 / Shift+方向键 | 移动选择 / 连续多选 | 同 | 列表焦点 |
| Alt+F4 | 关闭窗口（按 `confirm_on_exit` 决定是否确认） | 同 | 全局 |

**实现约束**：快捷键仅在对应焦点作用域内生效，`search-box` 聚焦时必须让文本编辑优先（FR-03 规则 6、AC-11-3）；快捷键绑定集中定义在 `ui` 层单一表内，便于与整个规范核对。

---

## 7. 视觉规范

### 7.1 主题与色板 token

三态：明色（Light）/ 暗色（Dark）/ 跟随系统（`ThemeMode::System`，读取 Windows 应用主题，Win7 无暗色 -> 退回明色）。所有颜色以 token 名引用，禁止在组件内硬编码色值。

| token | 明色 | 暗色 | 用途 |
| --- | --- | --- | --- |
| `bg.base` | `#F5F6F8` | `#16181C` | 窗口背景 |
| `bg.surface` | `#FFFFFF` | `#1E2126` | 列表/面板/对话框表面 |
| `bg.surface_alt` | `#EDEFF2` | `#262A31` | 表头、分组标题、隔行 |
| `border.default` | `#868B94` | `#737B89` | 分隔线、输入框边框（TC-THEME-005 复核后加深至 ≥3:1，见下注） |
| `border.strong` | `#7F858F` | `#7A8290` | 焦点环外侧、拖拽把手（TC-THEME-005 复核后加深至 ≥3:1，见下注） |
| `text.primary` | `#1A1C1F` | `#E6E8EB` | 正文、标题 |
| `text.secondary` | `#4B5158` | `#B5BAC2` | 次要信息 |
| `text.muted` | `#5F666E` | `#9AA1AA` | 占位、不可用说明 |
| `accent.primary` | `#1F5FBF` | `#6BA6FF` | 主按钮、选中态、链接 |
| `accent.on_primary` | `#FFFFFF` | `#0E1116` | 主色上的文字 |
| `state.danger` | `#B3261E` | `#FF6B60` | critical、错误、删除 |
| `state.warning` | `#7A5200` | `#E2B93B` | caution、超时、降级 |
| `state.success` | `#1E6B3A` | `#4CC38A` | safe、成功 |
| `state.info` | `#1F4E79` | `#7FB3E8` | 提示、说明 |
| `state.disabled_bg` | `#E4E7EB` | `#23272D` | 禁用控件背景 |
| `state.disabled_fg` | `#8A9099` | `#6C7278` | 禁用控件文字 |

- **对比度目标**：正文与背景 ≥ 4.5:1；大号文字（≥18pt 或 ≥14pt 粗体）≥ 3:1；非文本控件边界 ≥ 3:1。当前取值在设计上满足该目标，**QA 须在 M1 用对比度工具逐 token 复核**并记录到 `docs/QA-PLAN.md`（不满足则调整色值，不改 token 语义）。
- **TC-THEME-005 复核结论（2027-01-01，工程自检，QA 复验待做）**：以 WCAG 相对亮度公式逐 token 计算，落码 `crates/uninstaller-app/src/ui/theme.rs`（token 表 + 单测守卫 `ui/tests_theme.rs`）。**文本类 12 组全部达标**（明色最低 `text.muted`/`bg.surface` = 5.81:1，暗色最低 `state.danger`/`bg.surface` = 5.78:1）。**非文本边界原值不达标**：`border.default` 明/暗 = 1.42/1.41，`border.strong` 明/暗 = 1.97/2.04。处置：① `border.strong` 按本条规则加深为明 `#7F858F`（3.71 / 3.43）、暗 `#7A8290`（4.17 / 4.59），达 ≥3:1；② `border.default` 判定为**装饰性 hairline**（行分隔线、静态边框，非可交互控件边界），WCAG 1.4.11 不适用，保持原值并只要求可辨识（≥1.3）且明显弱于 `border.strong`，该口径已写入单测；③ `state.disabled_fg`/`state.disabled_bg`（2.59 / 3.08）按 WCAG 1.4.3 对**禁用控件**豁免，不调整。
- **待裁决（2027-01-02 已裁决并落码）**：`border.default` 不再按「装饰性 hairline」豁免，直接加深到达标——明 `#868B94`（3.42 / 3.17，对 `bg.surface` / `bg.base`）、暗 `#737B89`（3.79 / 4.17），仍弱于 `border.strong`（3.71 / 4.17 与 4.17 / 4.59），层次不变；单测 `border_default_meets_non_text_threshold_and_stays_weaker` 守住 ≥3:1 与「弱于 strong」两条。`state.disabled_fg`/`state.disabled_bg` 的禁用控件豁免维持。
- 跟随系统：仅切换 token 表，不改变布局与间距。
- `risk-badge` 颜色映射：`safe` → `state.success`、`caution` → `state.warning`、`critical` → `state.danger`，且**必须同时带文本标签**（safe/caution/critical 的本地化文案），不得仅用颜色区分。

### 7.2 字体与字号阶梯

| 角色 | 字体族（按优先级回退） | 字号 | 行高 | 字重 |
| --- | --- | --- | --- | --- |
| 窗口标题 / H1 | `Segoe UI`, `Microsoft YaHei UI`, `Microsoft JhengHei UI`, `sans-serif` | 20px | 28px | 600 |
| 对话框标题 / H2 | 同上 | 16px | 24px | 600 |
| 正文 | 同上 | 14px | 20px | 400 |
| 列表正文 | 同上 | 13px | 18px | 400 |
| 辅助文字 / 表头 | 同上 | 12px | 16px | 600（表头）/ 400（辅助） |
| 页脚版本 | 同上（等宽可读性优先） | 11px | 16px | 400 |

- 简体中文使用 `Microsoft YaHei UI`，繁体中文优先 `Microsoft JhengHei UI`（由 locale 决定字体顺序，仍以 `Segoe UI` 优先用于拉丁字符）。
- 高 DPI：所有像素值为逻辑像素，按 Windows 缩放（100%~200%）等比放大（NFR-05）。

### 7.3 间距与圆角

- 间距阶梯：`4 / 8 / 12 / 16 / 24 / 32` 逻辑像素；组件内边距 8，区块间距 16，页面边距 16。
- 圆角：控件 4px，面板/对话框 6px，徽标 10px。
- 列表行高 40px（默认），表头 32px，工具栏 44px，状态栏 26px。

### 7.4 图标规范

- **禁止使用 emoji 作为图标或状态标记**。图标一律为内置矢量图标（`egui` 绘制路径或单色 SVG 转 RGBA 纹理），单色 + `currentColor` 语义（跟随 `text.primary`/状态色）。
- 应用图标来自系统提取（32px 显示，48px 详情），提取失败使用分组默认图标（四组各一）。
- 图标尺寸：16 / 20 / 24 三档；可点击图标最小可点击区域 32×32 逻辑像素。

### 7.5 列表密度

| 档位 | 行高 | 字号 | 用途 |
| --- | --- | --- | --- |
| 宽松 | 48px | 14px | 低分辨率/触控 |
| 标准（默认） | 40px | 13px | 桌面默认 |
| 紧凑 | 32px | 12px | 高密度审阅复核清单 |

---

## 8. 多语言规范

### 8.1 语言优先级与回退

```text
简中 zh-CN（默认，全量基线） ← 繁中 zh-Hant（台湾用语） ← 英文 en
```

- 查找顺序：当前语言 → `zh-CN` → 键名（**不应出现**键名，出现即为缺陷）。
- 回退与日志级别（与 `docs/ARCHITECTURE.md` §15.6 规则 4、PRD AC-09-1 一致）：
  - **缺失翻译键**：回退 `zh-CN` 并记 **Debug**（简中 100% 覆盖为前提；若 `zh-CN` 亦缺失，才显示键名并记 **Warn**，视为缺陷单）。
  - **`AppConfig.language` 非法枚举值**（大小写变体、未知代码、空串）：回退 `zh-CN` 并记 **Warn**，保留原配置副本（FR-09 规则 3；AC-09-3）。
- `AppConfig.language` 仅接受 `zh-CN` / `zh-Hant` / `en`；非法值按上一条规则处理。
- 首次启动（无配置文件）：跟随系统 UI 语言（`GetUserDefaultUILanguage`），映射规则：`zh-CN`/`zh-SG` ⊂ → `zh-CN`；`zh-TW`/`zh-HK`/`zh-MO` → `zh-Hant`；其余 → `zh-CN`（其余语言在 M5 前一律简中，不做英文自动切换，避免半翻译界面）。
- 切换语言即时重绘，无需重启（FR-09 规则 5）。

### 8.2 台湾用语术语表（繁中必须遵守，AC-09-2）

| 简中 | 繁中（台湾） | 简中 | 繁中（台湾） |
| --- | --- | --- | --- |
| 设置 | 設定 | 搜索 | 搜尋 |
| 网格 | 網格 | 文件 | 檔案 |
| 复制 | 複製 | 导入 | 匯入 |
| 文件夹 | 資料夾 | 卸载 | 解除安裝 |
| 启动项 | 啟動項目 | 强制删除 | 強制刪除 |
| 残留 | 殘留 | 日志 | 記錄檔 |
| 导出 | 匯出 | 路径 | 路徑 |
| 注册表 | 登錄檔 | 服务 | 服務 |
| 图标 | 圖示 | 主题 | 佈景主題 |
| 管理员 | 系統管理員 | 权限 | 權限 |

### 8.3 文案风格

1. 简洁、可操作：优先动宾结构（「保存日志文件」「清空搜索」），避免语气词与感叹号。
2. 错误文案三段式：**发生了什么**（现象）→ **影响**（对用户/系统）→ **建议动作**（下一步）。
3. 危险动作按钮使用动词而非「确定/取消」（如「删除所选」「强制删除」）。
4. 不出现开发者术语（`HRESULT`、`PID` 可在详情区出现，但需配人话解释）。
5. 英文风格：Sentence case；按钮用动词；不使用缩写（除 OS、UAC、ETW、COM 等既有术语）。

### 8.4 本地化格式

| 项 | 规则 | 示例（zh-CN / en） |
| --- | --- | --- |
| 日期 | 短日期按系统区域；无时间信息时仅日期 | `2026-12-30` / `2026-12-30` |
| 时间 | 详情与日志用 `HH:mm:ss`（本地时间） | `16:39:02` |
| 字节 | 1024 进制，`KB/MB/GB`；1 位小数；估算前缀 `≈` | `1.2 MB` / `≈ 1.2 MB` |
| 条数（复数） | 英文区分 `1 item / N items`；中文不区分 | `1 item` / `34 items` |
| 百分比/进度 | `x / y` 与百分比并列，不四舍五入到 100% 以下却显示 100% | `99%` 封顶显示 `99%` |
| 数字分隔 | 使用系统区域设置 | `12,345` |

---

## 9. 无障碍

- **键盘全路径可达**：所有功能均可仅用键盘完成（含菜单、对话框、复核树、批量操作）；Tab 顺序按视觉顺序；模态对话框内焦点不逃逸（焦点陷阱）；关闭后焦点返回触发控件。
- **焦点可见**：焦点环 2px `border.strong` + 1px 内描边，明暗主题下对比度 ≥3:1；不得用颜色单独表示焦点。
- **高对比度**：支持 Windows 高对比度主题（检测到后使用系统色，禁用自定义 token）；语义不依赖颜色（`risk-badge` 带文本）。
- **屏幕阅读器**：经 egui 的 AccessKit 集成暴露控件角色、可访问名与状态（勾选框、按钮、列表项、进度条）；语义化 `id`（§10）同时用作无障碍标识；动态区域（进度、toast）通过状态变化通知而非焦点抢夺。
- **最小可点击区域**：32×32 逻辑像素（列表行内图标按钮 24×24 但行高 ≥32 时整体可点）。
- **缩放**：高 DPI 100%~200% 无裁剪、无重叠；最小窗口 960×600 时核心功能仍可用（列表 + 详情折叠为抽屉）。
- **动效**：默认无动画；不提供依赖时间和闪烁的提示（进度条脉冲符合「非闪烁」要求）。

---

## 10. 语义化 kebab-case id 全清单

> 所有 id 均在 `ui` 层的常量表中定义并集中登记；自动化测试与无障碍标识复用同一字符串。

| id | 组件 | 用途 | PRD 引用位置 |
| --- | --- | --- | --- |
| `app-shell` | 主窗口根容器 | 布局骨架与快捷键作用域 | FR-01、FR-14 |
| `toolbar-container` | 主工具栏容器 | 位置可调（上/下/侧） | FR-09 |
| `search-box` | 搜索输入框 | 即时模糊搜索、Esc 清空 | FR-02、FR-03、NFR-05 |
| `filter-bar` | 筛选栏 | 全部 / Traced / 最近安装 | FR-02 |
| `sort-header` | 列表表头 | 排序与列宽 | FR-02 |
| `app-list` | 应用列表 | 虚拟滚动、多选 | FR-01、FR-02、FR-07、NFR-05 |
| `app-list-toolbar` | 列表次级工具栏 | 批量与导出入口 | FR-01 |
| `app-detail-panel` | 详情面板 | 软件信息 | FR-01、FR-03 |
| `app-version` | 详情面板「版本」字段 | 显示选中应用版本 | FR-03 |
| `app-source-key` | 详情面板「来源键」字段 | 显示/复制来源键 | FR-03 |
| `group-switcher` | 底部分组切换 | 四分组（Win7 隐藏 Store） | FR-01、NFR-05 |
| `permission-banner` | 权限横幅 | 只读模式说明与提权入口 | FR-13 |
| `startup-elevation-flow` | 提权引导流程（横幅 + 动作） | 提权引导与失败提示 | FR-13 |
| `portable-status-bar` | 便携状态条 | 便携模式/只读目录提示 | FR-12 |
| `uninstall-wizard` | 卸载向导对话框 | 六步流程 | FR-04 |
| `wizard-progress` | 向导进度条 | 进度、倒计时、取消 | FR-04 |
| `wizard-review-tree` | 复核树 | 分组清单、汇总、勾选 | FR-04、FR-05、FR-06、FR-07、NFR-05 |
| `risk-badge` | 风险徽标 | safe/caution/critical 文本+颜色 | FR-05 |
| `pending-delete-panel` | 延迟删除面板 | 重启后待处理队列 | FR-05 |
| `force-removal-dialog` | 强制删除对话框 | 跳过卸载器的清理 | FR-06 |
| `batch-action-bar` | 批量操作栏 | 三种批量操作 | FR-07 |
| `batch-progress` | 批量进度 | 进度、取消、失败汇总 | FR-07 |
| `startup-list` | 启动项列表 | 启停、删除 | FR-07、FR-11 |
| `startup-detail-panel` | 启动项详情 | 命令行/来源/状态 | FR-11 |
| `startup-action-bar` | 启动项操作栏 | 启用/禁用/删除/新增 | FR-11 |
| `trace-install-dialog` | 安装追踪对话框 | 选择安装程序、追踪状态 | FR-10 |
| `export-dialog` | 导出对话框 | HTML/XML/CSV | FR-08 |
| `log-viewer` | 日志查看器 | 明细日志、保存 | FR-08 |
| `preferences-dialog` | 偏好设置对话框 | 全部分组设置 | FR-08、FR-09、FR-12 |
| `language-selector` | 语言选择器 | 三语言切换 | FR-09 |
| `theme-selector` | 主题选择器 | 明/暗/跟随系统 | FR-09 |
| `tray-menu` | 托盘菜单 | Install & Trace 等入口 | FR-10 |
| `app-version-footer` | 状态栏页脚版本 | 展示 `V0.1.0· build 2612301639` | NFR-05、NFR-06（页脚版本 id，与详情字段 `app-version` 区分，**不得同 id**） |

---

## 11. UI 状态与数据模型映射

| UI 元素 | 数据来源（`docs/DATA-MODEL.md`） | 派生/规则 |
| --- | --- | --- |
| `app-list` 行 | `InstalledApp`（`id`、`display_name`、`icon_cache_key`、`size_bytes`、`size_is_estimated`、`install_date`、`traced`、`recent_install`、`hidden`） | 虚拟滚动仅取可视区行；图标按可视区懒加载 |
| `sort-header` 状态 | `AppConfig.sorting` / `columns` | 变更即持久化 |
| `search-box` / `filter-bar` | 无（视图态） | 归一化字符串使用 `display_name_norm` / `publisher_norm` / `install_location` |
| `app-detail-panel` | `InstalledApp` 全字段（`uninstall_command_sanitized` 而非 `uninstall_command`） | 估算大小显示 `≈`；不可用显示原因 |
| `group-switcher` 计数 | 按 `group` 聚合 | 计数之和 = 去重后条目总数（AC-01-2） |
| `wizard-review-tree` | `Vec<CleanupItem>`（`risk`、`locked`、`selected`、`origin`、`size_bytes`、`reason`） | 分组顺序与排序见 `docs/DATA-MODEL.md` §5.2 |
| `risk-badge` | `CleanupItem.risk` + `locked` | 文本 = 风险枚举本地化；`locked` 追加锁标记与原因 |
| `pending-delete-panel` | `Vec<PendingDeleteEntry>` | 按 `state`、`depth` 排序；展示 `attempts` 与 `last_error` |
| `batch-progress` | `BatchJob`（`current_index`、`results`、`counts`） | 失败项汇总取 `outcome ∈ {partial, failed}` |
| `startup-list` | `Vec<StartupEntry>`（`enabled`、`enabled_mechanism`、`source`、`scope`、`limited_access`） | 启用机制不同则详情面板给不同解释文案 |
| `preferences-dialog` | `AppConfig` | 枚举非法值回退默认并记 Warn |
| `export-dialog` | `ExportPayload` | 模块/格式决定可选范围 |
| `log-viewer` | `Vec<UninstallLogEntry>` + 会话元信息 | 级别过滤按 `LogResult` 与 `logging.level` |
| `app-version-footer` | 编译期 `VERSION` + build | 与 README/CHANGELOG 一致（NFR-06） |

---

## 12. 关键界面验收清单（映射 PRD 验收标准）

| 界面/流程 | 验收点 | 对应 AC |
| --- | --- | --- |
| 首屏与扫描 | 缓存命中时首屏 ≤2s 可见（首次无缓存 ≤8s，仅记录基准）；万级条目**阶段 A** ≤3s 后列表可交互；阶段 B（大小/图标）异步且不阻塞列表与滚动；分组计数与去重后条目数一致；F5 与增量刷新无闪烁 | AC-01-1、AC-01-2、AC-01-3、AC-01-4 |
| 搜索与排序 | 输入变更 ≤100ms 出结果；Esc 一次清空；排序/列宽重启后保持 | AC-02-1、AC-02-2、AC-02-3、AC-02-4 |
| 详情与跳转 | Ctrl+R / Ctrl+E / Ctrl+W / Ctrl+G 各自成功或给出失败原因；非法 URL 不异常；估算大小有标记 | AC-03-1、AC-03-2、AC-03-3 |
| 卸载向导 | 两组条目数准确；取消勾选项零删除且日志可查；超时三选项可用；每次调用有日志；任意阶段可取消 | AC-04-1、AC-04-2、AC-04-3、AC-04-4 |
| 残留清理 | 每项含路径/键、来源、风险、勾选；默认勾选严格等于 safe；白名单不可默认勾选；占用项进队列且重启后可查 | AC-05-1、AC-05-2、AC-05-3、AC-05-4 |
| 强制删除 | 不调用任何 `UninstallString`；清单覆盖服务/驱动/COM/关联/快捷方式/残留；unpin 在删除前且日志可见；critical 默认不勾选 | AC-06-1、AC-06-2、AC-06-3、AC-06-4 |
| 批量操作 | Ctrl/Shift 多选与高亮一致；合并清单条目数正确；`Batch Remove Entries` 前后磁盘与注册表无变化；进度与取消行为及日志完整 | AC-07-1、AC-07-2、AC-07-3、AC-07-4 |
| 导出与日志 | HTML 离线可开且无卸载命令明文；XML 可解析且勾选状态一致；失败项每次尝试有错误码；级别切换即时生效且含版本/build | AC-08-1、AC-08-2、AC-08-3、AC-08-4 |
| 多语言与主题 | 简中覆盖 100%，缺失键回退并记日志；繁中术语抽检通过；非法语言值回退简中；跟随系统主题与三种工具栏位置不溢出 | AC-09-1、AC-09-2、AC-09-3、AC-09-4 |
| 安装追踪 | 安装后条目显示 Traced，复核窗口展示追踪残留；嵌套合并、追加不重复；ETW 不可用给出降级提示不崩溃 | AC-10-1、AC-10-2、AC-10-3、AC-10-4（服务残留由 CLI 与服务/任务清单核对） |
| 启动项管理 | 禁用状态与任务管理器一致（Win8+）；新增项 F5 后可见可再操作；快捷键不冲突；删除有确认、无权项有提示 | AC-11-1、AC-11-2、AC-11-3、AC-11-4 |
| 便携模式 | 运行前后注册表/服务无差异；换盘符偏好保留；需服务入口不可用且有原因；只读目录不崩溃且有提示 | AC-12-1、AC-12-2、AC-12-3、AC-12-4 |
| 权限 | 标准安装版启动即请求管理员（`requireAdministrator`；拒绝 UAC 时进程不被创建，需用户重新启动）；**asInvoker 形态**（便携版 / 非管理员组 / 策略禁止提权）以只读运行，只读功能可用且有拦截说明；便携模式无任何提权入口（D6）；无静默失败且日志含错误码 | AC-13-1、AC-13-2、AC-13-3 |
| CLI | 五个参数可脚本化验证退出码正确；未知参数非零 + 用法；单实例转发；`/uninstall_service` 幂等 | AC-14-1、AC-14-2、AC-14-3、AC-14-4 |

---

## 13. 与其他文档的一致性说明

1. 语义化 id 的取值与 PRD §4 各 FR 的「关联界面/模块」逐字一致；唯一新增为 `app-version-footer`（用于状态栏页脚，避免与详情字段 `app-version` 同名，见 §10 注）。
2. 色板、字号、间距为设计基线，实现集中在 `ui/theme`；QA 在 M1 复核对比度（§7.1）。
3. 界面行为与 `docs/ARCHITECTURE.md` §8（安全策略网关）、§9（子系统）保持单向一致：界面只呈现网关判定结果，不自行计算风险或放行写操作。
4. 与 PRD 的技术复核发现（含 Win7 启动项禁用机制、UWP 启动项完整性、ETW 服务定位）统一记录在 `docs/ARCHITECTURE.md` §14，本文件不重复登记。
5. **NFR-02（兼容性）落点**：能力不足时的界面降级逐项落在 §5.1 全局状态矩阵与 §4.9 托盘说明——Win7 无 `StartupApproved` 时在启动项详情标注「由本工具托管」（§3.2）、无托盘能力时仅保留主窗口（§4.9）、OpenGL < 2.0 时进入独立错误界面（§5.1）；能力探测口径见 `docs/ARCHITECTURE.md` §15.5，验收见本文件 §12。
6. **NFR-03（权限）落点**：只读降级与提权引导落在 §4.10（`permission-banner`、`startup-elevation-flow`）与 §5.1「只读态」状态；便携模式零例外（D6）落在 §4.10 便携提示与 §5.1 只读态行的「无提权入口」；无权限项以「需管理员」为禁用原因并可查（§5.4 禁止无原因禁用），错误文案带错误码（§5.4）。权限字段来源见 `docs/DATA-MODEL.md` §9 的 FR-13 行。
7. **NFR-07（可靠性）落点**：界面不持有未落盘的删除意图——待重启项以 `docs/DATA-MODEL.md` §2.8 持久化队列为准并由 `pending-delete-panel` 呈现（§4.4），失败项与回执在 `log-viewer` 可查（§4.7）；取消与中断后「已完成动作摘要」必须可见（§5.3）。


