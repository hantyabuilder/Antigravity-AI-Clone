//! Module lsp_client::protocol::protocol_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolValidatorUnit {
    config: ProtocolValidatorConfig,
    active: bool,
}

impl ProtocolValidatorUnit {
    #[must_use]
    pub const fn new(config: ProtocolValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
