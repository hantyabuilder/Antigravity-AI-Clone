//! Module agent_orchestrator::coder::coder_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderDispatcherUnit {
    config: CoderDispatcherConfig,
    active: bool,
}

impl CoderDispatcherUnit {
    #[must_use]
    pub const fn new(config: CoderDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
