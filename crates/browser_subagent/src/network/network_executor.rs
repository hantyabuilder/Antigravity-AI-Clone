//! Module browser_subagent::network::network_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkExecutorUnit {
    config: NetworkExecutorConfig,
    active: bool,
}

impl NetworkExecutorUnit {
    #[must_use]
    pub const fn new(config: NetworkExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
