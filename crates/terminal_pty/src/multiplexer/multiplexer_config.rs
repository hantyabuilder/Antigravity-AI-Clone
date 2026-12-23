//! Module terminal_pty::multiplexer::multiplexer_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiplexerConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiplexerConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiplexerConfigUnit {
    config: MultiplexerConfigConfig,
    active: bool,
}

impl MultiplexerConfigUnit {
    #[must_use]
    pub const fn new(config: MultiplexerConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
