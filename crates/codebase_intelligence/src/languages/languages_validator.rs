//! Module codebase_intelligence::languages::languages_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesValidatorUnit {
    config: LanguagesValidatorConfig,
    active: bool,
}

impl LanguagesValidatorUnit {
    #[must_use]
    pub const fn new(config: LanguagesValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
