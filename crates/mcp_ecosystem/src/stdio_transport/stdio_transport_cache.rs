//! Module mcp_ecosystem::stdio_transport::stdio_transport_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioTransportCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StdioTransportCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StdioTransportCacheUnit {
    config: StdioTransportCacheConfig,
    active: bool,
}

impl StdioTransportCacheUnit {
    #[must_use]
    pub const fn new(config: StdioTransportCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
