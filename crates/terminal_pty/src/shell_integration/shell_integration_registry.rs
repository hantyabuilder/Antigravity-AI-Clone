//! Module terminal_pty::shell_integration::shell_integration_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationRegistryUnit {
    config: ShellIntegrationRegistryConfig,
    active: bool,
}

impl ShellIntegrationRegistryUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
