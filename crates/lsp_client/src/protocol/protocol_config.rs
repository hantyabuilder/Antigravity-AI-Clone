//! Module lsp_client::protocol::protocol_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolConfigUnit {
    config: ProtocolConfigConfig,
    active: bool,
}

impl ProtocolConfigUnit {
    #[must_use]
    pub const fn new(config: ProtocolConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
