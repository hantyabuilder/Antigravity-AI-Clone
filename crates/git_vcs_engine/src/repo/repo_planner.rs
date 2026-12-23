//! Module git_vcs_engine::repo::repo_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoPlannerUnit {
    config: RepoPlannerConfig,
    active: bool,
}

impl RepoPlannerUnit {
    #[must_use]
    pub const fn new(config: RepoPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
