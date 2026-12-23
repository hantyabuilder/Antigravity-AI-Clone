//! Module codebase_intelligence::languages::languages_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesStateUnit {
    config: LanguagesStateConfig,
    active: bool,
}

impl LanguagesStateUnit {
    #[must_use]
    pub const fn new(config: LanguagesStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
