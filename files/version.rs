//! Static build info for Nmap 7 Pro.

pub const BUILD_VERSION: &str  = "v1.7.27";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "081b934abe71";
pub const BUILD_TIMESTAMP: u64 = 1772502937;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Nmap 7 Pro", BUILD_VERSION, BUILD_CHANNEL)
}
