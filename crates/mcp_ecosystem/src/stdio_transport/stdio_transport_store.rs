//! Module mcp_ecosystem::stdio_transport::stdio_transport_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioTransportStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StdioTransportStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StdioTransportStoreUnit {
    config: StdioTransportStoreConfig,
    active: bool,
}

impl StdioTransportStoreUnit {
    #[must_use]
    pub const fn new(config: StdioTransportStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
