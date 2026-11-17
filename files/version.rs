//! Static build info for Parallels Desktop Business 2026.

pub const BUILD_VERSION: &str  = "v3.4.19";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5ad68b605e81";
pub const BUILD_TIMESTAMP: u64 = 1792330965;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Parallels Desktop Business 2026", BUILD_VERSION, BUILD_CHANNEL)
}
