//! Module lsp_client::transport::transport_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransportValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransportValidatorUnit {
    config: TransportValidatorConfig,
    active: bool,
}

impl TransportValidatorUnit {
    #[must_use]
    pub const fn new(config: TransportValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
