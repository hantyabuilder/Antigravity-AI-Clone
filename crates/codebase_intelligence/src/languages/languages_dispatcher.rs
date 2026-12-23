//! Module codebase_intelligence::languages::languages_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesDispatcherUnit {
    config: LanguagesDispatcherConfig,
    active: bool,
}

impl LanguagesDispatcherUnit {
    #[must_use]
    pub const fn new(config: LanguagesDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
