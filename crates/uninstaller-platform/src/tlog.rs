// 临时埋点（排障用，稍后还原）
fn tlog(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("E:\\Github\\rust-uninstaller\\.tmp\\msi.log")
    {
        let _ = writeln!(f, "{msg}");
        let _ = f.flush();
    }
}
