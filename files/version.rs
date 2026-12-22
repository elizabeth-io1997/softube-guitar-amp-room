//! Static build info for Softube Guitar Amp Room.

pub const BUILD_VERSION: &str  = "v4.8.24";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "0b2654101a71";
pub const BUILD_TIMESTAMP: u64 = 1794185210;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Softube Guitar Amp Room", BUILD_VERSION, BUILD_CHANNEL)
}
