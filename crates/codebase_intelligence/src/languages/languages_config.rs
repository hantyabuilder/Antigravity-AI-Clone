//! Module codebase_intelligence::languages::languages_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesConfigUnit {
    config: LanguagesConfigConfig,
    active: bool,
}

impl LanguagesConfigUnit {
    #[must_use]
    pub const fn new(config: LanguagesConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
