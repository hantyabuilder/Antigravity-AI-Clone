//! Module terminal_pty::shell_integration::shell_integration_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationBuilderUnit {
    config: ShellIntegrationBuilderConfig,
    active: bool,
}

impl ShellIntegrationBuilderUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
