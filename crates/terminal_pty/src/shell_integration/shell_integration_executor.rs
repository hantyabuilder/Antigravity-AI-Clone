//! Module terminal_pty::shell_integration::shell_integration_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationExecutorUnit {
    config: ShellIntegrationExecutorConfig,
    active: bool,
}

impl ShellIntegrationExecutorUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
