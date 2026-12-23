//! Module agent_orchestrator::coder::coder_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderExecutorUnit {
    config: CoderExecutorConfig,
    active: bool,
}

impl CoderExecutorUnit {
    #[must_use]
    pub const fn new(config: CoderExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
