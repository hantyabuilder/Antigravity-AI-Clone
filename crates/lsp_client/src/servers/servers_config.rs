//! Module lsp_client::servers::servers_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersConfigUnit {
    config: ServersConfigConfig,
    active: bool,
}

impl ServersConfigUnit {
    #[must_use]
    pub const fn new(config: ServersConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
