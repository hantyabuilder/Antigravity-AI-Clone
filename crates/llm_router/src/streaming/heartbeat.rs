//! Module llm_router::streaming::heartbeat.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeartbeatConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HeartbeatConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HeartbeatUnit {
    config: HeartbeatConfig,
    active: bool,
}

impl HeartbeatUnit {
    #[must_use]
    pub const fn new(config: HeartbeatConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
