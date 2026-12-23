//! Module lsp_client::servers::servers_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersBuilderUnit {
    config: ServersBuilderConfig,
    active: bool,
}

impl ServersBuilderUnit {
    #[must_use]
    pub const fn new(config: ServersBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
