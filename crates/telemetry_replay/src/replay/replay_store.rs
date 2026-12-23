//! Module telemetry_replay::replay::replay_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReplayStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReplayStoreUnit {
    config: ReplayStoreConfig,
    active: bool,
}

impl ReplayStoreUnit {
    #[must_use]
    pub const fn new(config: ReplayStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
