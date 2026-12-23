//! Module lsp_client::transport::transport_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransportStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransportStateUnit {
    config: TransportStateConfig,
    active: bool,
}

impl TransportStateUnit {
    #[must_use]
    pub const fn new(config: TransportStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
