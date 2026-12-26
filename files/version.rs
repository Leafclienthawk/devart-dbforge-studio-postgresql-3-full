//! Static build info for Devart Dbforge Studio Postgresql 3 Full.

pub const BUILD_VERSION: &str  = "v1.2.15";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "6898a50b1c06";
pub const BUILD_TIMESTAMP: u64 = 1717564973;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Devart Dbforge Studio Postgresql 3 Full", BUILD_VERSION, BUILD_CHANNEL)
}
