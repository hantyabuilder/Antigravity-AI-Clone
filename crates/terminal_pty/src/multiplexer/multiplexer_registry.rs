//! Module terminal_pty::multiplexer::multiplexer_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiplexerRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiplexerRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiplexerRegistryUnit {
    config: MultiplexerRegistryConfig,
    active: bool,
}

impl MultiplexerRegistryUnit {
    #[must_use]
    pub const fn new(config: MultiplexerRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
