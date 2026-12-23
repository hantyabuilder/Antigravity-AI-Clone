//! Module browser_subagent::qa_runner::qa_runner_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerCacheUnit {
    config: QaRunnerCacheConfig,
    active: bool,
}

impl QaRunnerCacheUnit {
    #[must_use]
    pub const fn new(config: QaRunnerCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
