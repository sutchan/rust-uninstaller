// crates/uninstaller-app/build_support.rs v0.1.0
// `build.rs` 的渲染与资源编译部分（`include!` 展开，不作为独立模块编译）：
// 生成 `resources/app.rc`（图标 + `RT_MANIFEST` + VERSIONINFO），并把它编译嵌入二进制。
// 资源编译器优先级：`embed-resource`（`rc.exe` / `windres`）→ 自建 `windres` 调用
// （`RC_WINDRES` 指定程序、`RC_PREPROCESSOR` 指定预处理器，如 `cl.exe /EP`）→ 告警跳过。

/// 生成 `resources/app.rc` 内容（UTF-8 BOM + code_page 65001）：图标 + `RT_MANIFEST` + VERSIONINFO。
/// manifest 必须**字节原样**嵌入（windres 实测不改写内容，只要求源文件是合法 XML；
/// 早期「SxS 无效 Xml」的真实根因是 manifest 注释里出现了连续两个连字符）。
fn render_rc(
    icon_path: &Path,
    manifest_path: &Path,
    version: &str,
    build_id: &str,
) -> String {
    let icon = icon_path.to_string_lossy().replace('\\', "\\\\");
    let manifest = manifest_path.to_string_lossy().replace('\\', "\\\\");
    let (v1, v2, v3) = version_tuple(version);
    let product_version = format!("V{version} build {build_id}");
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str("#pragma code_page(65001)\n");
    out.push_str(&format!("1 ICON \"{icon}\"\n"));
    out.push_str(&format!("1 24 \"{manifest}\"\n\n"));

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

/// 编译并嵌入资源：先 `embed-resource`，失败回退自建 `windres`，两者都不可用只告警。
fn embed_resources(rc_path: &Path) {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        embed_resource::compile(rc_path, embed_resource::NONE).manifest_required()
    }));
    let reason = match outcome {
        Ok(Ok(())) => return,
        Ok(Err(err)) => err.to_string(),
        Err(_) => "资源编译器不可用或执行失败".to_string(),
    };
    if windres_embed(rc_path) {
        return;
    }
    println!(
        "cargo:warning=资源编译已跳过（{reason}）：缺少 rc.exe/windres 或 Windows SDK；\
         安装/发布构建须在带 Windows SDK 的环境重新构建以嵌入 manifest 与图标"
    );
}

/// 回退路径：用 `RC_WINDRES`（缺省查 PATH 的 `windres`）+ `RC_PREPROCESSOR` 编译 `.rc`，
/// 产物直接作为链接参数（COFF 对象，GNU 与 MSVC 链接器均接受）。
fn windres_embed(rc_path: &Path) -> bool {
    let Some(windres) = which(env::var("RC_WINDRES").ok().as_deref().unwrap_or("windres")) else {
        return false;
    };
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap_or_else(|_| ".".to_string()));
    let obj = out_dir.join("app_res.o");
    let mut cmd = std::process::Command::new(&windres);
    cmd.args(["-O", "coff", "-c", "65001", "-i"])
        .arg(rc_path)
        .arg("-o")
        .arg(&obj);
    if let Ok(pre) = env::var("RC_PREPROCESSOR") {
        cmd.arg(format!("--preprocessor={pre}"));
        for token in ["/EP", "/nologo"] {
            cmd.arg(format!("--preprocessor-arg={token}"));
        }
    }
    match cmd.status() {
        Ok(s) if s.success() && obj.is_file() => {
            println!("cargo:rustc-link-arg={}", obj.display());
            true
        }
        _ => false,
    }
}

/// 在 PATH 中查找可执行文件（只做存在性判断，不执行）。
fn which(name: &str) -> Option<PathBuf> {
    let candidate = Path::new(name);
    if candidate.is_file() {
        return Some(candidate.to_path_buf());
    }
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
}
