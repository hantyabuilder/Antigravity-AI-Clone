//! Module terminal_pty::multiplexer::multiplexer_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiplexerCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiplexerCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiplexerCacheUnit {
    config: MultiplexerCacheConfig,
    active: bool,
}

impl MultiplexerCacheUnit {
    #[must_use]
    pub const fn new(config: MultiplexerCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
