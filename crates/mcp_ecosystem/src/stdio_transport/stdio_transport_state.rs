//! Module mcp_ecosystem::stdio_transport::stdio_transport_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioTransportStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StdioTransportStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StdioTransportStateUnit {
    config: StdioTransportStateConfig,
    active: bool,
}

impl StdioTransportStateUnit {
    #[must_use]
    pub const fn new(config: StdioTransportStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
