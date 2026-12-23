//! Module browser_subagent::qa_runner::qa_runner_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerValidatorUnit {
    config: QaRunnerValidatorConfig,
    active: bool,
}

impl QaRunnerValidatorUnit {
    #[must_use]
    pub const fn new(config: QaRunnerValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
