//! Module git_vcs_engine::diff_engine::diff_engine_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineCacheUnit {
    config: DiffEngineCacheConfig,
    active: bool,
}

impl DiffEngineCacheUnit {
    #[must_use]
    pub const fn new(config: DiffEngineCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
