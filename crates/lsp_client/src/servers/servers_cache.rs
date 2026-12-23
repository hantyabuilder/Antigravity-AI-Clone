//! Module lsp_client::servers::servers_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersCacheUnit {
    config: ServersCacheConfig,
    active: bool,
}

impl ServersCacheUnit {
    #[must_use]
    pub const fn new(config: ServersCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
