//! Module codebase_intelligence::languages::languages_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesPlannerUnit {
    config: LanguagesPlannerConfig,
    active: bool,
}

impl LanguagesPlannerUnit {
    #[must_use]
    pub const fn new(config: LanguagesPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
