//! Module terminal_pty::shell_integration::shell_integration_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationCodecUnit {
    config: ShellIntegrationCodecConfig,
    active: bool,
}

impl ShellIntegrationCodecUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
