//! Module git_vcs_engine::history::history_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryValidatorUnit {
    config: HistoryValidatorConfig,
    active: bool,
}

impl HistoryValidatorUnit {
    #[must_use]
    pub const fn new(config: HistoryValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
