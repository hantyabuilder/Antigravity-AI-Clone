//! Module lsp_client::transport::transport_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransportPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransportPlannerUnit {
    config: TransportPlannerConfig,
    active: bool,
}

impl TransportPlannerUnit {
    #[must_use]
    pub const fn new(config: TransportPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
