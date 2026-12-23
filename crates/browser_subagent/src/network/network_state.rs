//! Module browser_subagent::network::network_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkStateUnit {
    config: NetworkStateConfig,
    active: bool,
}

impl NetworkStateUnit {
    #[must_use]
    pub const fn new(config: NetworkStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
