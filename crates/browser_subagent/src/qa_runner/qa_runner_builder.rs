//! Module browser_subagent::qa_runner::qa_runner_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerBuilderUnit {
    config: QaRunnerBuilderConfig,
    active: bool,
}

impl QaRunnerBuilderUnit {
    #[must_use]
    pub const fn new(config: QaRunnerBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
