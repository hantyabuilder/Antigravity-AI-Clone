//! Module lsp_client::transport::transport_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransportConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransportConfigUnit {
    config: TransportConfigConfig,
    active: bool,
}

impl TransportConfigUnit {
    #[must_use]
    pub const fn new(config: TransportConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
