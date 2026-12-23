//! Module codebase_intelligence::repomap::repomap_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapExecutorUnit {
    config: RepomapExecutorConfig,
    active: bool,
}

impl RepomapExecutorUnit {
    #[must_use]
    pub const fn new(config: RepomapExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
