//! Module browser_subagent::qa_runner::qa_runner_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerStoreUnit {
    config: QaRunnerStoreConfig,
    active: bool,
}

impl QaRunnerStoreUnit {
    #[must_use]
    pub const fn new(config: QaRunnerStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
