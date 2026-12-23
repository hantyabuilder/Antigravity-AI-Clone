//! Module git_vcs_engine::diff_engine::diff_engine_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEnginePlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEnginePlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEnginePlannerUnit {
    config: DiffEnginePlannerConfig,
    active: bool,
}

impl DiffEnginePlannerUnit {
    #[must_use]
    pub const fn new(config: DiffEnginePlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
