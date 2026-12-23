//! Module terminal_pty::pty::pty_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyCacheUnit {
    config: PtyCacheConfig,
    active: bool,
}

impl PtyCacheUnit {
    #[must_use]
    pub const fn new(config: PtyCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
