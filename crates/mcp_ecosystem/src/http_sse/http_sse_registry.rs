//! Module mcp_ecosystem::http_sse::http_sse_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HttpSseRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HttpSseRegistryUnit {
    config: HttpSseRegistryConfig,
    active: bool,
}

impl HttpSseRegistryUnit {
    #[must_use]
    pub const fn new(config: HttpSseRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
