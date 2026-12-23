//! Module terminal_pty::shell_integration::shell_integration_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShellIntegrationPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShellIntegrationPlannerUnit {
    config: ShellIntegrationPlannerConfig,
    active: bool,
}

impl ShellIntegrationPlannerUnit {
    #[must_use]
    pub const fn new(config: ShellIntegrationPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
