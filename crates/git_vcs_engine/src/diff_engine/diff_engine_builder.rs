//! Module git_vcs_engine::diff_engine::diff_engine_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineBuilderUnit {
    config: DiffEngineBuilderConfig,
    active: bool,
}

impl DiffEngineBuilderUnit {
    #[must_use]
    pub const fn new(config: DiffEngineBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
