//! Module lsp_client::protocol::protocol_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolHandlerUnit {
    config: ProtocolHandlerConfig,
    active: bool,
}

impl ProtocolHandlerUnit {
    #[must_use]
    pub const fn new(config: ProtocolHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
