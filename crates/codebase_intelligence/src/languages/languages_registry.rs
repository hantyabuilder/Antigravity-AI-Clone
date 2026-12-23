//! Module codebase_intelligence::languages::languages_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesRegistryUnit {
    config: LanguagesRegistryConfig,
    active: bool,
}

impl LanguagesRegistryUnit {
    #[must_use]
    pub const fn new(config: LanguagesRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
