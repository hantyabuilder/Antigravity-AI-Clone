//! Module mcp_ecosystem::stdio_transport::stdio_transport_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioTransportBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StdioTransportBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StdioTransportBuilderUnit {
    config: StdioTransportBuilderConfig,
    active: bool,
}

impl StdioTransportBuilderUnit {
    #[must_use]
    pub const fn new(config: StdioTransportBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
