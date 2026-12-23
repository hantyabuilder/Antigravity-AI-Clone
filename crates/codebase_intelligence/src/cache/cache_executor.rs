//! Module codebase_intelligence::cache::cache_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheExecutorUnit {
    config: CacheExecutorConfig,
    active: bool,
}

impl CacheExecutorUnit {
    #[must_use]
    pub const fn new(config: CacheExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
