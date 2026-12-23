//! Module terminal_pty::shell_integration::shell_integration_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationParserUnit {
    config: ShellIntegrationParserConfig,
    active: bool,
}

impl ShellIntegrationParserUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
