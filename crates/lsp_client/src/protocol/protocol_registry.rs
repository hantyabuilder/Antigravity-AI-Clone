//! Module lsp_client::protocol::protocol_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolRegistryUnit {
    config: ProtocolRegistryConfig,
    active: bool,
}

impl ProtocolRegistryUnit {
    #[must_use]
    pub const fn new(config: ProtocolRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
