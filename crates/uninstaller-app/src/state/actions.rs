// crates/uninstaller-app/src/state/actions.rs v0.1.0
//! 详情面板四项跳转（T13，`docs/PRD.md` AC-03-1/AC-03-2）。
//!
//! 拆成两层：`resolve` 只做纯判定（只读拦截、缺数据、URL 方案校验），`execute` 才落到
//! `uninstaller_platform::shell` 的 Win32 调用——判定层可单测，失败一律降级为复制文本并给出
//! 提示（不弹模态、不阻断操作）。

use egui::Context;
use uninstaller_core::types::app::InstalledApp;
use uninstaller_platform::shell;

use super::AppState;

/// 四个跳转动作（Ctrl+R / Ctrl+E / Ctrl+W / Ctrl+G）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jump {
    /// 定位注册表来源键（只读模式下被拦截）。
    Registry,
    /// 在资源管理器中定位安装目录。
    Folder,
    /// 打开发布者官网（仅 `http`/`https`）。
    Website,
    /// 用默认浏览器 Google 搜索应用名。
    Google,
}

impl Jump {
    /// 全部跳转（详情面板按钮与快捷键共用同一枚举，保证口径一致）。
    pub const ALL: [Self; 4] = [Self::Registry, Self::Folder, Self::Website, Self::Google];

    /// 按钮与菜单文案。
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Registry => "注册表（Ctrl+R）",
            Self::Folder => "安装目录（Ctrl+E）",
            Self::Website => "官网（Ctrl+W）",
            Self::Google => "搜索（Ctrl+G）",
        }
    }

    /// 详情面板按钮上的短文案（快捷键提示见 [`Self::label`]）。
    #[must_use]
    pub fn short_label(self) -> &'static str {
        match self {
            Self::Registry => "注册表",
            Self::Folder => "目录",
            Self::Website => "官网",
            Self::Google => "搜索",
        }
    }

    /// 只读模式下被拦截的动作（AC-13-2：注册表跳转在只读清单之外）。
    #[must_use]
    pub fn blocked_in_read_only(self) -> bool {
        matches!(self, Self::Registry)
    }
}

/// `resolve` 的判定结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    /// 只读模式拦截。
    ReadOnlyBlocked,
    /// 条目缺少该动作所需数据。
    Missing(&'static str),
    /// 注册表键路径。
    Registry(String),
    /// 安装目录。
    Folder(String),
    /// 官网 URL（已通过方案校验）。
    Url(String),
    /// Google 搜索 URL。
    Search(String),
}

/// 动作执行结果：状态栏文案 + 需要写入剪贴板的降级文本。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// 状态栏反馈文案。
    pub message: String,
    /// 非空时写入剪贴板（降级路径）。
    pub clipboard: Option<String>,
}

impl Outcome {
    fn plain(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            clipboard: None,
        }
    }

    fn copied(message: impl Into<String>, text: String) -> Self {
        Self {
            message: message.into(),
            clipboard: Some(text),
        }
    }
}

/// 纯判定：给定条目、动作与权限形态，决定实际要做什么。
#[must_use]
pub fn resolve(jump: Jump, app: &InstalledApp, read_only: bool) -> Plan {
    if read_only && jump.blocked_in_read_only() {
        return Plan::ReadOnlyBlocked;
    }
    match jump {
        Jump::Registry => match source_key(app) {
            Some(key) => Plan::Registry(key),
            None => Plan::Missing("该条目没有注册表来源键"),
        },
        Jump::Folder => match install_location(app) {
            Some(path) => Plan::Folder(path),
            None => Plan::Missing("该条目没有安装位置"),
        },
        Jump::Website => match app.homepage_url.as_deref().map(str::trim) {
            Some(url) if shell::is_allowed_url(url) => Plan::Url(url.to_string()),
            Some(_) => Plan::Missing("官网链接不是 http/https，已拦截"),
            None => Plan::Missing("该条目没有官网链接"),
        },
        Jump::Google => {
            let query = search_query(app);
            if query.is_empty() {
                Plan::Missing("没有可用于搜索的名称")
            } else {
                Plan::Search(shell::google_query_url(&query))
            }
        }
    }
}

/// 执行判定结果并落到 Win32（失败降级为复制文本）。
#[must_use]
pub fn execute(plan: Plan) -> Outcome {
    match plan {
        Plan::ReadOnlyBlocked => {
            Outcome::plain("只读模式：注册表跳转已拦截（完成 AC-13-2 写操作拦截清单）")
        }
        Plan::Missing(reason) => Outcome::plain(reason),
        Plan::Registry(key) => match shell::open_registry(&key) {
            Ok(()) => Outcome::plain("已定位注册表来源键"),
            Err(_) => Outcome::copied("注册表跳转失败，已复制来源键", key),
        },
        Plan::Folder(path) => match shell::open_folder(std::path::Path::new(&path), true) {
            Ok(()) => Outcome::plain("已在资源管理器中定位安装目录"),
            Err(_) => Outcome::copied("打开安装目录失败，已复制路径", path),
        },
        Plan::Url(url) => match shell::open_url(&url) {
            Ok(()) => Outcome::plain("已在默认浏览器打开官网"),
            Err(_) => Outcome::copied("打开官网失败，已复制链接", url),
        },
        Plan::Search(url) => match shell::open_url(&url) {
            Ok(()) => Outcome::plain("已用默认浏览器搜索该应用"),
            Err(_) => Outcome::copied("搜索失败，已复制链接", url),
        },
    }
}

/// 界面入口：判定 + 执行 + 状态栏反馈 + 剪贴板降级。
pub fn run(state: &mut AppState, ctx: &Context, jump: Jump) {
    let read_only = state.capabilities.read_only;
    let Some(app) = state.single_selected().cloned() else {
        state.status = "请先选中一条应用".to_string();
        return;
    };
    let outcome = execute(resolve(jump, &app, read_only));
    if let Some(text) = outcome.clipboard {
        ctx.copy_text(text);
    }
    state.status = outcome.message;
}

/// 来源键优先取扫描记录，其次取注册表键路径。
fn source_key(app: &InstalledApp) -> Option<String> {
    app.source_keys
        .first()
        .cloned()
        .or_else(|| app.registry_key_path.clone())
        .map(|key| key.trim().to_string())
        .filter(|key| !key.is_empty())
}

/// 安装位置（去掉首尾空白，空值视为缺失）。
fn install_location(app: &InstalledApp) -> Option<String> {
    app.install_location
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(ToString::to_string)
}

/// 搜索关键词：名称 + 发布者（发布者缺失时只用名称）。
fn search_query(app: &InstalledApp) -> String {
    let name = app.display_name.trim();
    match app.publisher.as_deref().map(str::trim) {
        Some(publisher) if !publisher.is_empty() => format!("{name} {publisher}"),
        _ => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uninstaller_core::types::app::InstalledApp;
    use uninstaller_core::types::group::AppGroup;

    fn sample() -> InstalledApp {
        let mut app = crate::test_fixture::app("7zip", "7-Zip 26 (x64)", AppGroup::Apps);
        app.publisher = Some("Igor Pavlov".to_string());
        app.install_location = Some("C:\\Program Files\\7-Zip".to_string());
        app.homepage_url = Some("https://www.7-zip.org/".to_string());
        app
    }

    #[test]
    fn read_only_blocks_registry_only() {
        let app = sample();
        assert_eq!(
            resolve(Jump::Registry, &app, true),
            Plan::ReadOnlyBlocked,
            "只读模式下注册表跳转必须拦截"
        );
        for jump in [Jump::Folder, Jump::Website, Jump::Google] {
            assert!(
                !matches!(resolve(jump, &app, true), Plan::ReadOnlyBlocked),
                "{jump:?} 属只读清单内能力（AC-13-2）"
            );
        }
    }

    #[test]
    fn invalid_scheme_is_intercepted_without_panic() {
        let mut app = sample();
        app.homepage_url = Some("file:///C:/Windows/System32".to_string());
        assert_eq!(
            resolve(Jump::Website, &app, false),
            Plan::Missing("官网链接不是 http/https，已拦截")
        );
        app.homepage_url = None;
        assert_eq!(
            resolve(Jump::Website, &app, false),
            Plan::Missing("该条目没有官网链接")
        );
    }

    #[test]
    fn missing_data_is_reported_per_action() {
        let mut app = sample();
        app.source_keys.clear();
        app.registry_key_path = None;
        app.install_location = Some("   ".to_string());
        assert_eq!(
            resolve(Jump::Registry, &app, false),
            Plan::Missing("该条目没有注册表来源键")
        );
        assert_eq!(
            resolve(Jump::Folder, &app, false),
            Plan::Missing("该条目没有安装位置")
        );
    }

    #[test]
    fn google_plan_uses_name_and_publisher() {
        let app = sample();
        match resolve(Jump::Google, &app, false) {
            Plan::Search(url) => {
                assert_eq!(
                    url,
                    "https://www.google.com/search?q=7-Zip+26+%28x64%29+Igor+Pavlov"
                );
            }
            other => panic!("期望搜索 URL，实际 {other:?}"),
        }
    }

    #[test]
    fn execute_degrades_to_clipboard_on_platform_error() {
        // 平台调用失败（空键由 Win32 侧拒绝）时降级为复制文本，不静默。
        let outcome = execute(Plan::Registry(String::new()));
        assert_eq!(outcome.clipboard.as_deref(), Some(""));
        assert!(outcome.message.contains("已复制"));
        let outcome = execute(Plan::ReadOnlyBlocked);
        assert!(outcome.message.contains("只读模式"));
        assert!(outcome.clipboard.is_none());
    }
}
