//! Static build info for Tracktion Waveform 13 Free.

pub const BUILD_VERSION: &str  = "v2.7.22";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5925ac85ccab";
pub const BUILD_TIMESTAMP: u64 = 1734051573;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Tracktion Waveform 13 Free", BUILD_VERSION, BUILD_CHANNEL)
}
