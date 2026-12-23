//! Module agent_orchestrator::coder::coder_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderBuilderUnit {
    config: CoderBuilderConfig,
    active: bool,
}

impl CoderBuilderUnit {
    #[must_use]
    pub const fn new(config: CoderBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
