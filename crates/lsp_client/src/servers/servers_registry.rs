//! Module lsp_client::servers::servers_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersRegistryUnit {
    config: ServersRegistryConfig,
    active: bool,
}

impl ServersRegistryUnit {
    #[must_use]
    pub const fn new(config: ServersRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
