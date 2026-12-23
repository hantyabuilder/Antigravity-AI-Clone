//! Module mcp_ecosystem::host::host_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HostPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HostPlannerUnit {
    config: HostPlannerConfig,
    active: bool,
}

impl HostPlannerUnit {
    #[must_use]
    pub const fn new(config: HostPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
