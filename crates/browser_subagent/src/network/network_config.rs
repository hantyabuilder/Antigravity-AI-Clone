//! Module browser_subagent::network::network_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkConfigUnit {
    config: NetworkConfigConfig,
    active: bool,
}

impl NetworkConfigUnit {
    #[must_use]
    pub const fn new(config: NetworkConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
