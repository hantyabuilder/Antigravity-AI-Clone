//! Module git_vcs_engine::diff_engine::diff_engine_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineStateUnit {
    config: DiffEngineStateConfig,
    active: bool,
}

impl DiffEngineStateUnit {
    #[must_use]
    pub const fn new(config: DiffEngineStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
