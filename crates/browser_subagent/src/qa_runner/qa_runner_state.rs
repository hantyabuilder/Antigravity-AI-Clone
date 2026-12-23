//! Module browser_subagent::qa_runner::qa_runner_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerStateUnit {
    config: QaRunnerStateConfig,
    active: bool,
}

impl QaRunnerStateUnit {
    #[must_use]
    pub const fn new(config: QaRunnerStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
