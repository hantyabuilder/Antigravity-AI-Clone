//! Module agent_orchestrator::dag::dag_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagCodecUnit {
    config: DagCodecConfig,
    active: bool,
}

impl DagCodecUnit {
    #[must_use]
    pub const fn new(config: DagCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
