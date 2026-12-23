//! Module terminal_pty::shell_integration::shell_integration_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationStoreUnit {
    config: ShellIntegrationStoreConfig,
    active: bool,
}

impl ShellIntegrationStoreUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
