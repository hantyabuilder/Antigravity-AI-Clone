//! Module terminal_pty::osc133::osc133_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133CacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133CacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133CacheUnit {
    config: Osc133CacheConfig,
    active: bool,
}

impl Osc133CacheUnit {
    #[must_use]
    pub const fn new(config: Osc133CacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
