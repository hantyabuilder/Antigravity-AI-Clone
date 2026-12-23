//! Module agent_orchestrator::coder::coder_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderHandlerUnit {
    config: CoderHandlerConfig,
    active: bool,
}

impl CoderHandlerUnit {
    #[must_use]
    pub const fn new(config: CoderHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
