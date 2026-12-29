//! Updates: what the update address returns, whether it's newer, and checking the installer's fingerprint.
//! Money Grove only goes online when you ask it to check, or have turned on the check at opening (off at
//! first). An update is installed only when you choose Install now. The going online is the app's job.

use serde::Deserialize;
use sha2::{Digest, Sha256};

/// Where the update file is published: attached to the latest release on GitHub, the same address the C#
/// Money Grove checks, so 4.x is offered 5.0. "UpdateFeedUrl" in the app's settings overrides it, for testing.
pub const FEED_URL: &str = "https://github.com/LittleBird319/MoneyGrove/releases/latest/download/update.json";

/// What the update address returns (update.json, in the C# Money Grove's own form).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct UpdateInfo {
    #[serde(rename = "Version", default)]
    pub version: String,
    #[serde(rename = "Notes", default)]
    pub notes: Option<String>,
    #[serde(rename = "InstallerUrl", default)]
    pub installer_url: String,
    #[serde(rename = "Sha256", default)]
    pub sha256: String,
}

/// The update information, or None when it can't be read or leaves something out.
pub fn read_info(json: &str) -> Option<UpdateInfo> {
    let info: UpdateInfo = serde_json::from_str(json.trim_start_matches('\u{feff}')).ok()?;
    (!info.version.trim().is_empty() && !info.installer_url.trim().is_empty() && !info.sha256.trim().is_empty()).then_some(info)
}

/// A version like 0.7.0 as numbers to compare; None when it isn't one.
pub fn parse_version(v: &str) -> Option<Vec<u64>> {
    let parts: Option<Vec<u64>> = v.trim().split('.').map(|p| p.parse().ok()).collect();
    parts.filter(|p| (2..=4).contains(&p.len()))
}

/// Whether `newer` is a later version than `current` (1.2 is the same as 1.2.0).
pub fn is_newer(newer: &str, current: &str) -> bool {
    match (parse_version(newer), parse_version(current)) {
        (Some(mut a), Some(mut b)) => {
            let n = a.len().max(b.len());
            a.resize(n, 0);
            b.resize(n, 0);
            a > b
        }
        _ => false,
    }
}

pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether the downloaded installer is the one the update file describes.
pub fn fingerprint_matches(data: &[u8], published: &str) -> bool {
    sha256_hex(data).eq_ignore_ascii_case(published.trim())
}

/// Only secure addresses are used.
pub fn is_https(url: &str) -> bool {
    url.trim().to_ascii_lowercase().starts_with("https://")
}
