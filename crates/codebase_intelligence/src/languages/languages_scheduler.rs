//! Module codebase_intelligence::languages::languages_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesSchedulerUnit {
    config: LanguagesSchedulerConfig,
    active: bool,
}

impl LanguagesSchedulerUnit {
    #[must_use]
    pub const fn new(config: LanguagesSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
