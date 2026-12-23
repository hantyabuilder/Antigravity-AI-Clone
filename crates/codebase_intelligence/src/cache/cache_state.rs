//! Module codebase_intelligence::cache::cache_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheStateUnit {
    config: CacheStateConfig,
    active: bool,
}

impl CacheStateUnit {
    #[must_use]
    pub const fn new(config: CacheStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
