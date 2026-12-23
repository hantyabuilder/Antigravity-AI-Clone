//! Module lsp_client::servers::servers_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersPlannerUnit {
    config: ServersPlannerConfig,
    active: bool,
}

impl ServersPlannerUnit {
    #[must_use]
    pub const fn new(config: ServersPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
