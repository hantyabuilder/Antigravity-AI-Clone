//! Module git_vcs_engine::diff_engine::diff_engine_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineExecutorUnit {
    config: DiffEngineExecutorConfig,
    active: bool,
}

impl DiffEngineExecutorUnit {
    #[must_use]
    pub const fn new(config: DiffEngineExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
