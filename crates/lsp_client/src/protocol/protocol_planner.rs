//! Module lsp_client::protocol::protocol_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolPlannerUnit {
    config: ProtocolPlannerConfig,
    active: bool,
}

impl ProtocolPlannerUnit {
    #[must_use]
    pub const fn new(config: ProtocolPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
