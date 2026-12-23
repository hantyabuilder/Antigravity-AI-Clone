//! Module git_vcs_engine::diff_engine::diff_engine_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineConfigUnit {
    config: DiffEngineConfigConfig,
    active: bool,
}

impl DiffEngineConfigUnit {
    #[must_use]
    pub const fn new(config: DiffEngineConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
