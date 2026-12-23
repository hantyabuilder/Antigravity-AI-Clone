//! Module browser_subagent::network::network_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkBuilderUnit {
    config: NetworkBuilderConfig,
    active: bool,
}

impl NetworkBuilderUnit {
    #[must_use]
    pub const fn new(config: NetworkBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
