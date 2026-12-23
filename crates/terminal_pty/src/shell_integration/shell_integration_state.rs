//! Module terminal_pty::shell_integration::shell_integration_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationStateUnit {
    config: ShellIntegrationStateConfig,
    active: bool,
}

impl ShellIntegrationStateUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
