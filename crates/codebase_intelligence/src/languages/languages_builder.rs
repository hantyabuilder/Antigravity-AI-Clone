//! Module codebase_intelligence::languages::languages_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesBuilderUnit {
    config: LanguagesBuilderConfig,
    active: bool,
}

impl LanguagesBuilderUnit {
    #[must_use]
    pub const fn new(config: LanguagesBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
