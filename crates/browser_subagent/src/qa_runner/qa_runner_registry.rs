//! Module browser_subagent::qa_runner::qa_runner_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerRegistryUnit {
    config: QaRunnerRegistryConfig,
    active: bool,
}

impl QaRunnerRegistryUnit {
    #[must_use]
    pub const fn new(config: QaRunnerRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
