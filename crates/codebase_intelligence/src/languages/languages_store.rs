//! Module codebase_intelligence::languages::languages_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesStoreUnit {
    config: LanguagesStoreConfig,
    active: bool,
}

impl LanguagesStoreUnit {
    #[must_use]
    pub const fn new(config: LanguagesStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
