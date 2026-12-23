//! Module lsp_client::protocol::protocol_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolStoreUnit {
    config: ProtocolStoreConfig,
    active: bool,
}

impl ProtocolStoreUnit {
    #[must_use]
    pub const fn new(config: ProtocolStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
