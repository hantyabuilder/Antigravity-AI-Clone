//! Module editor_core::syntax::language_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguageRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguageRegistryUnit {
    config: LanguageRegistryConfig,
    active: bool,
}

impl LanguageRegistryUnit {
    #[must_use]
    pub const fn new(config: LanguageRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
