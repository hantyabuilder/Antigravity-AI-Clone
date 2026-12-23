//! Module terminal_pty::shell_integration::shell_integration_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationConfigUnit {
    config: ShellIntegrationConfigConfig,
    active: bool,
}

impl ShellIntegrationConfigUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
