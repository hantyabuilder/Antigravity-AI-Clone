//! Module lsp_client::servers::servers_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersValidatorUnit {
    config: ServersValidatorConfig,
    active: bool,
}

impl ServersValidatorUnit {
    #[must_use]
    pub const fn new(config: ServersValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
