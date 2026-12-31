// crates/uninstaller-app/build.rs v0.1.0
//! 构建脚本（docs/ARCHITECTURE.md §15.4「`build.rs` 契约（app）」）：
//! 1. 读仓库根 `VERSION` 与 `CARGO_PKG_VERSION` 比对，不一致即 `panic!`（B6）；
//! 2. 生成 build 号 `yymmddhhmm`（`BUILD_ID` 环境变量优先，否则取构建时 UTC 时间），
//!    只注入 `APP_VERSION` / `APP_BUILD_ID`，**不回写任何仓库文件**（D8/Q-08）；
//! 3. 写 `resources/app.rc`（运行时生成，不入库）：图标 + VERSIONINFO；
//! 4. 按 feature 二选一嵌入 manifest（`manifest-installed` → `app.manifest`；
//!    `manifest-portable` → `app.portable.manifest`），**同时开启即终止构建**（B5），都未开按默认；
//! 5. 输出 `rerun-if-changed` / `rerun-if-env-changed`；禁止网络访问与执行外部程序，
//!    资源编译由 `embed-resource` 完成，缺 `rc.exe` 时只告警跳过、不崩溃。

use std::env;
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("cargo:rerun-if-changed=VERSION");
    println!("cargo:rerun-if-env-changed=BUILD_ID");

    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string()));
    // crates/uninstaller-app → crates → 仓库根
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .map_or_else(|| manifest_dir.clone(), Path::to_path_buf);
    let resources_dir = repo_root.join("resources");
    println!("cargo:rerun-if-changed={}", resources_dir.display());

    // 1. 版本一致性断言（B6）
    let version = read_version(&repo_root);
    let pkg_version = env::var("CARGO_PKG_VERSION").unwrap_or_default();
    if version != pkg_version {
        panic!("VERSION({version}) 与 CARGO_PKG_VERSION({pkg_version}) 不一致：版本号唯一来源为仓库根 VERSION（D8/Q-08）");
    }

    // 2. build 号（只注入，不回写）
    let build_id = match env::var("BUILD_ID") {
        Ok(v) if is_valid_build_id(&v) => v,
        _ => utc_build_id_now(),
    };
    println!("cargo:rustc-env=APP_VERSION={version}");
    println!("cargo:rustc-env=APP_BUILD_ID={build_id}");

    // 3. feature 互斥（B5）与 manifest 选择
    let installed = env::var_os("CARGO_FEATURE_MANIFEST_INSTALLED").is_some();
    let portable = env::var_os("CARGO_FEATURE_MANIFEST_PORTABLE").is_some();
    if installed && portable {
        panic!("feature `manifest-installed` 与 `manifest-portable` 互斥，禁止同时开启（B5）");
    }
    let manifest_name = if portable {
        "app.portable.manifest"
    } else {
        "app.manifest"
    };
    let manifest_path = resources_dir.join(manifest_name);
    if !manifest_path.is_file() {
        panic!("缺少 manifest 文件：{}", manifest_path.display());
    }

    // 4. 生成 resources/app.rc（图标 + VERSIONINFO）
    let icon_path = repo_root.join("assets").join("app.ico");
    let rc_path = resources_dir.join("app.rc");
    let rc_source = render_rc(&icon_path, &version, &build_id);
    if let Err(err) = fs::write(&rc_path, rc_source) {
        panic!("写入 {} 失败：{err}", rc_path.display());
    }
    println!("cargo:rerun-if-changed={}", icon_path.display());
    println!("cargo:rerun-if-changed={}", manifest_path.display());
    println!(
        "cargo:rerun-if-changed={}",
        resources_dir.join("app.manifest").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        resources_dir.join("app.portable.manifest").display()
    );

    // 5. 嵌入资源：rc.exe / windres 缺失时优雅跳过，不使 build.rs 崩溃
    embed_resources(&rc_path);
}

/// 读取仓库根 `VERSION` 并去除首尾空白。
fn read_version(repo_root: &Path) -> String {
    let path = repo_root.join("VERSION");
    let raw =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("无法读取 {}：{e}", path.display()));
    let version = raw.trim().to_string();
    if version.is_empty() {
        panic!("{} 为空：版本号唯一来源不得为空", path.display());
    }
    version
}

/// 校验 `BUILD_ID` 是否为 `yymmddhhmm`（恰好 10 位数字）。
fn is_valid_build_id(raw: &str) -> bool {
    raw.len() == 10 && raw.bytes().all(|b| b.is_ascii_digit())
}

/// 按构建时 UTC 时间生成 `yymmddhhmm`。
fn utc_build_id_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    build_id_from_unix(secs)
}

/// 由 Unix 秒计算 `yymmddhhmm`（纯整数运算，避免时区/夏令时依赖）。
fn build_id_from_unix(unix_secs: u64) -> String {
    let days = i64::try_from(unix_secs / 86_400).unwrap_or(0);
    let rem = unix_secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    format!(
        "{:02}{:02}{:02}{:02}{:02}",
        year.rem_euclid(100),
        month,
        day,
        hour,
        minute
    )
}

/// 天数（1970-01-01 起）转公历年月日（Howard Hinnant 的 civil_from_days 算法）。
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let month = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    (if month <= 2 { year + 1 } else { year }, month, day)
}

/// 生成 `resources/app.rc` 内容（UTF-8 BOM + code_page 65001，保证 `·` 不乱码）。
fn render_rc(icon_path: &Path, version: &str, build_id: &str) -> String {
    let icon = icon_path.to_string_lossy().replace('\\', "\\\\");
    let (v1, v2, v3) = version_tuple(version);
    let product_version = format!("V{version}\u{00B7} build {build_id}");
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str("#pragma code_page(65001)\n");
    out.push_str("1 ICON \"");
    out.push_str(&icon);
    out.push_str("\"\n\n");
    out.push_str("1 VERSIONINFO\n");
    out.push_str(&format!("FILEVERSION {v1},{v2},{v3},0\n"));
    out.push_str(&format!("PRODUCTVERSION {v1},{v2},{v3},0\n"));
    out.push_str(
        "FILEFLAGSMASK 0x3fL\nFILEFLAGS 0x0L\nFILEOS 0x40004L\nFILETYPE 0x1L\nFILESUBTYPE 0x0L\n",
    );
    out.push_str("BEGIN\n  BLOCK \"StringFileInfo\"\n  BEGIN\n    BLOCK \"040904b0\"\n    BEGIN\n");
    for (key, value) in [
        ("CompanyName", "rust-uninstaller contributors"),
        ("FileDescription", "rust-uninstaller"),
        ("FileVersion", version),
        ("InternalName", "rust-uninstaller"),
        ("OriginalFilename", "rust-uninstaller.exe"),
        ("ProductName", "rust-uninstaller"),
        ("ProductVersion", product_version.as_str()),
    ] {
        out.push_str(&format!("      VALUE \"{key}\", \"{value}\"\n"));
    }
    out.push_str("    END\n  END\n  BLOCK \"VarFileInfo\"\n  BEGIN\n    VALUE \"Translation\", 0x409, 1200\n  END\nEND\n");
    out
}

/// 把 `0.1.0` 拆成 VERSIONINFO 用的三段数值（非数字段按 0）。
fn version_tuple(version: &str) -> (u32, u32, u32) {
    let mut parts = version.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// 调用 `embed-resource` 编译 `.rc` 并嵌入；`rc.exe`/`windres` 缺失或失败时只告警不崩溃。
fn embed_resources(rc_path: &Path) {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        embed_resource::compile(rc_path, embed_resource::NONE).manifest_required()
    }));
    let reason = match outcome {
        Ok(Ok(())) => return,
        Ok(Err(err)) => err.to_string(),
        Err(_) => "资源编译器不可用或执行失败".to_string(),
    };
    println!(
        "cargo:warning=资源编译已跳过（{reason}）：缺少 rc.exe/windres 或 Windows SDK；\
         安装/发布构建须在带 Windows SDK 的环境重新构建以嵌入 manifest 与图标"
    );
}
