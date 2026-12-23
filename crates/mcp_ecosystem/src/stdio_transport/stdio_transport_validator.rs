//! Module mcp_ecosystem::stdio_transport::stdio_transport_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioTransportValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StdioTransportValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StdioTransportValidatorUnit {
    config: StdioTransportValidatorConfig,
    active: bool,
}

impl StdioTransportValidatorUnit {
    #[must_use]
    pub const fn new(config: StdioTransportValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
