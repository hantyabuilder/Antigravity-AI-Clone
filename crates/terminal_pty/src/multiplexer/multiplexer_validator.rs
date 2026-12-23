//! Module terminal_pty::multiplexer::multiplexer_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiplexerValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiplexerValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiplexerValidatorUnit {
    config: MultiplexerValidatorConfig,
    active: bool,
}

impl MultiplexerValidatorUnit {
    #[must_use]
    pub const fn new(config: MultiplexerValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
