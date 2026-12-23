//! Module lsp_client::servers::servers_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersStoreUnit {
    config: ServersStoreConfig,
    active: bool,
}

impl ServersStoreUnit {
    #[must_use]
    pub const fn new(config: ServersStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
