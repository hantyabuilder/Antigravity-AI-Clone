//! Module codebase_intelligence::pagerank::pagerank_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankExecutorUnit {
    config: PagerankExecutorConfig,
    active: bool,
}

impl PagerankExecutorUnit {
    #[must_use]
    pub const fn new(config: PagerankExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
