//! Module terminal_pty::osc133::osc133_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133PlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133PlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133PlannerUnit {
    config: Osc133PlannerConfig,
    active: bool,
}

impl Osc133PlannerUnit {
    #[must_use]
    pub const fn new(config: Osc133PlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
