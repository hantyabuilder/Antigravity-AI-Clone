//! Module terminal_pty::pty::pty_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyPlannerUnit {
    config: PtyPlannerConfig,
    active: bool,
}

impl PtyPlannerUnit {
    #[must_use]
    pub const fn new(config: PtyPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
