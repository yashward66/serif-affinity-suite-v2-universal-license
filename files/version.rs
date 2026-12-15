//! Static build info for Serif Affinity Suite V2 Universal License.

pub const BUILD_VERSION: &str  = "v3.4.10";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "3a0e829f7cd3";
pub const BUILD_TIMESTAMP: u64 = 1719331882;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Serif Affinity Suite V2 Universal License", BUILD_VERSION, BUILD_CHANNEL)
}
