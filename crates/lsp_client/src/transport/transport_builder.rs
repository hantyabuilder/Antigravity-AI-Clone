//! Module lsp_client::transport::transport_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransportBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransportBuilderUnit {
    config: TransportBuilderConfig,
    active: bool,
}

impl TransportBuilderUnit {
    #[must_use]
    pub const fn new(config: TransportBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
