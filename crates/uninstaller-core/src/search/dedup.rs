// crates/uninstaller-core/src/search/dedup.rs v0.1.0
//! 去重键与确定性 `AppId` 指纹（docs/DATA-MODEL.md §2.3/§3.1、docs/ARCHITECTURE.md §15.4）。
//!
//! 规则写死并可单测：`canonical = norm(name) + U+001F + norm(publisher) + U+001F + anchor`，
//! `AppId = sha256(canonical)[0..16]` 置 RFC 4122 v4 位后按 8-4-4-4-12 小写输出。

use sha2::{Digest, Sha256};

use super::normalize::{normalize_name, normalize_path_for_compare};

/// 锚点：`ProductCode`（含 Appx PackageFamilyName）优先，其次安装路径，最后无锚点。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum DedupAnchor {
    /// 优先：MSI ProductCode 或 Appx PackageFamilyName。
    ProductCode(String),
    /// 次优：`normalize_path_for_compare(InstallLocation)`。
    InstallLocation(String),
    /// 兜底：仅 (名称, 发布者) 相同即视为同一应用。
    None,
}

impl DedupAnchor {
    /// 按优先级从原始字段挑选锚点（空串视为缺失）。
    #[must_use]
    pub fn select(product_code: Option<&str>, install_location: Option<&str>) -> Self {
        if let Some(pc) = product_code.map(str::trim).filter(|s| !s.is_empty()) {
            return Self::ProductCode(pc.to_uppercase());
        }
        if let Some(loc) = install_location.map(str::trim).filter(|s| !s.is_empty()) {
            return Self::InstallLocation(normalize_path_for_compare(loc));
        }
        Self::None
    }

    /// canonical 拼接中的锚点段。
    #[must_use]
    pub fn canonical_segment(&self) -> String {
        match self {
            Self::ProductCode(code) => format!("pc:{}", code.to_uppercase()),
            Self::InstallLocation(loc) => format!("loc:{}", normalize_path_for_compare(loc)),
            Self::None => "none".to_string(),
        }
    }
}

/// 去重键：**不含来源键**（否则 32/64 位视图与 HKCU/HKLM 的同名条目永不合并）。
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DedupKey {
    /// `normalize_name(DisplayName)`。
    pub display_name_norm: String,
    /// `normalize_name(Publisher)`，缺失为空串。
    pub publisher_norm: String,
    /// 第三段锚点。
    pub anchor: DedupAnchor,
}

impl DedupKey {
    /// 由原始字段构造去重键。
    #[must_use]
    pub fn new(display_name: &str, publisher: Option<&str>, anchor: DedupAnchor) -> Self {
        Self {
            display_name_norm: normalize_name(display_name),
            publisher_norm: normalize_name(publisher.unwrap_or("")),
            anchor,
        }
    }

    /// 拼接串：字段数固定为 3，空字段用空串占位（保证不与其他记录撞串）。
    #[must_use]
    pub fn canonical_string(&self) -> String {
        format!(
            "{}\u{1F}{}\u{1F}{}",
            self.display_name_norm,
            self.publisher_norm,
            self.anchor.canonical_segment()
        )
    }

    /// 由去重键派生稳定 `AppId`。
    #[must_use]
    pub fn app_id(&self) -> String {
        app_id_from_canonical(&self.canonical_string())
    }
}

/// 由 canonical 串计算 `AppId`（sha256 前 16 字节 + v4 位 + 8-4-4-4-12 小写）。
#[must_use]
pub fn app_id_from_canonical(canonical: &str) -> String {
    let digest = Sha256::digest(canonical.as_bytes());
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    // 版本位置 4（bit 12..15 置 0100）；RFC 4122 变体位 10
    bytes[6] = (bytes[6] & 0x0F) | 0x40;
    bytes[8] = (bytes[8] & 0x3F) | 0x80;
    format_uuid(&bytes)
}

/// 把 16 字节格式化为 `8-4-4-4-12` 小写十六进制。
fn format_uuid(b: &[u8; 16]) -> String {
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// 便捷入口：由原始字段直接得到 `AppId`。
#[must_use]
pub fn app_id_for(
    display_name: &str,
    publisher: Option<&str>,
    product_code: Option<&str>,
    install_location: Option<&str>,
) -> String {
    let anchor = DedupAnchor::select(product_code, install_location);
    DedupKey::new(display_name, publisher, anchor).app_id()
}

/// `sha256` 前 8 位十六进制（注册表备份文件名用：`<seq>-<hex8>.reg`）。
#[must_use]
pub fn sha256_hex8(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    digest[..4].iter().map(|x| format!("{x:02x}")).collect()
}

/// 注册表备份文件名（`docs/ARCHITECTURE.md` §15.4）。
#[must_use]
pub fn backup_file_name(seq: u32, key_path: &str) -> String {
    format!("{seq}-{}.reg", sha256_hex8(key_path))
}

/// 图标缓存键：`sha256:<hex 前 16 位>:<size>`（输入为 `+` 连接的 4 段）。
#[must_use]
pub fn icon_cache_key(source_type: &str, source_path: &str, index: i32, size: u32) -> String {
    let material = format!("{source_type}+{source_path}+{index}+{size}");
    let digest = Sha256::digest(material.as_bytes());
    let hex16: String = digest[..8].iter().map(|x| format!("{x:02x}")).collect();
    format!("sha256:{hex16}:{size}")
}
