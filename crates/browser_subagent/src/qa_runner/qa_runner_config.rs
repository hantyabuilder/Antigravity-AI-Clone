//! Module browser_subagent::qa_runner::qa_runner_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerConfigUnit {
    config: QaRunnerConfigConfig,
    active: bool,
}

impl QaRunnerConfigUnit {
    #[must_use]
    pub const fn new(config: QaRunnerConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
