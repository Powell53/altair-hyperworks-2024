//! Static build info for Altair Hyperworks 2024.

pub const BUILD_VERSION: &str  = "v3.9.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5e1d0ebc7c7e";
pub const BUILD_TIMESTAMP: u64 = 1748584650;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Altair Hyperworks 2024", BUILD_VERSION, BUILD_CHANNEL)
}
