//! Module codebase_intelligence::cache::cache_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheBuilderUnit {
    config: CacheBuilderConfig,
    active: bool,
}

impl CacheBuilderUnit {
    #[must_use]
    pub const fn new(config: CacheBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
