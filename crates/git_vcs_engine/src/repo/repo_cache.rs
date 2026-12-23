//! Module git_vcs_engine::repo::repo_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoCacheUnit {
    config: RepoCacheConfig,
    active: bool,
}

impl RepoCacheUnit {
    #[must_use]
    pub const fn new(config: RepoCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
