//! Static build info for Terragen 4 Professional.

pub const BUILD_VERSION: &str  = "v2.5.17";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "0119c54704bb";
pub const BUILD_TIMESTAMP: u64 = 1706008758;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Terragen 4 Professional", BUILD_VERSION, BUILD_CHANNEL)
}
