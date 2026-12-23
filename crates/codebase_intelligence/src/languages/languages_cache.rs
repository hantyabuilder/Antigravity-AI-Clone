//! Module codebase_intelligence::languages::languages_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesCacheUnit {
    config: LanguagesCacheConfig,
    active: bool,
}

impl LanguagesCacheUnit {
    #[must_use]
    pub const fn new(config: LanguagesCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
