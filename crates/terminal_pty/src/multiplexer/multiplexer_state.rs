//! Module terminal_pty::multiplexer::multiplexer_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiplexerStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiplexerStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiplexerStateUnit {
    config: MultiplexerStateConfig,
    active: bool,
}

impl MultiplexerStateUnit {
    #[must_use]
    pub const fn new(config: MultiplexerStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
