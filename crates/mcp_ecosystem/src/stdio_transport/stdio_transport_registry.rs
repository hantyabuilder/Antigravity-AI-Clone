//! Module mcp_ecosystem::stdio_transport::stdio_transport_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioTransportRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StdioTransportRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StdioTransportRegistryUnit {
    config: StdioTransportRegistryConfig,
    active: bool,
}

impl StdioTransportRegistryUnit {
    #[must_use]
    pub const fn new(config: StdioTransportRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
