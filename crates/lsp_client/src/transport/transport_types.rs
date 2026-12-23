//! Module lsp_client::transport::transport_types.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportTypesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransportTypesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransportTypesUnit {
    config: TransportTypesConfig,
    active: bool,
}

impl TransportTypesUnit {
    #[must_use]
    pub const fn new(config: TransportTypesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
