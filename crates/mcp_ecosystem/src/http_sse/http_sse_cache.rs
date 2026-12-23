//! Module mcp_ecosystem::http_sse::http_sse_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HttpSseCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HttpSseCacheUnit {
    config: HttpSseCacheConfig,
    active: bool,
}

impl HttpSseCacheUnit {
    #[must_use]
    pub const fn new(config: HttpSseCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
