//! Module lsp_client::transport::transport_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransportCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransportCacheUnit {
    config: TransportCacheConfig,
    active: bool,
}

impl TransportCacheUnit {
    #[must_use]
    pub const fn new(config: TransportCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
