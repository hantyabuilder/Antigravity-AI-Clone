//! Module codebase_intelligence::cache::cache_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheValidatorUnit {
    config: CacheValidatorConfig,
    active: bool,
}

impl CacheValidatorUnit {
    #[must_use]
    pub const fn new(config: CacheValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
