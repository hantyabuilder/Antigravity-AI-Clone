//! Module lsp_client::lifecycle::lifecycle_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecyclePlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecyclePlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecyclePlannerUnit {
    config: LifecyclePlannerConfig,
    active: bool,
}

impl LifecyclePlannerUnit {
    #[must_use]
    pub const fn new(config: LifecyclePlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
