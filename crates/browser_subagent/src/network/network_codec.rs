//! Module browser_subagent::network::network_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkCodecUnit {
    config: NetworkCodecConfig,
    active: bool,
}

impl NetworkCodecUnit {
    #[must_use]
    pub const fn new(config: NetworkCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
