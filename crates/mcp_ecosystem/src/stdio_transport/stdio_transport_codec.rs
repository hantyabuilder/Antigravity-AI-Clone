//! Module mcp_ecosystem::stdio_transport::stdio_transport_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioTransportCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StdioTransportCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StdioTransportCodecUnit {
    config: StdioTransportCodecConfig,
    active: bool,
}

impl StdioTransportCodecUnit {
    #[must_use]
    pub const fn new(config: StdioTransportCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
