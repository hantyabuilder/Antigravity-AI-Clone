//! Module codebase_intelligence::languages::languages_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagesExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LanguagesExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LanguagesExecutorUnit {
    config: LanguagesExecutorConfig,
    active: bool,
}

impl LanguagesExecutorUnit {
    #[must_use]
    pub const fn new(config: LanguagesExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
