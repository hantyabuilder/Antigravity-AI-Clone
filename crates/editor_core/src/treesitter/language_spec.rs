//! Module editor_core::treesitter::language_spec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageSpecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguageSpecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguageSpecUnit {
    config: LanguageSpecConfig,
    active: bool,
}

impl LanguageSpecUnit {
    #[must_use]
    pub const fn new(config: LanguageSpecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
