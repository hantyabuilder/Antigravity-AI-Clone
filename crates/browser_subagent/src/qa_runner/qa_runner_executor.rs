//! Module browser_subagent::qa_runner::qa_runner_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerExecutorUnit {
    config: QaRunnerExecutorConfig,
    active: bool,
}

impl QaRunnerExecutorUnit {
    #[must_use]
    pub const fn new(config: QaRunnerExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
