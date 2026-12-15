//! Static build info for Vienna Symphonic Library Bbo Prometheus.

pub const BUILD_VERSION: &str  = "v2.8.15";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d9300faec3cd";
pub const BUILD_TIMESTAMP: u64 = 1765324713;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Vienna Symphonic Library Bbo Prometheus", BUILD_VERSION, BUILD_CHANNEL)
}
