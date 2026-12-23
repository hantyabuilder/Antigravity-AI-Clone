//! Module terminal_pty::shell_integration::shell_integration_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationValidatorUnit {
    config: ShellIntegrationValidatorConfig,
    active: bool,
}

impl ShellIntegrationValidatorUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
