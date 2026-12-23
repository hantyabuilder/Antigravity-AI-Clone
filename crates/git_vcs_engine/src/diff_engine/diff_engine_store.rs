//! Module git_vcs_engine::diff_engine::diff_engine_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineStoreUnit {
    config: DiffEngineStoreConfig,
    active: bool,
}

impl DiffEngineStoreUnit {
    #[must_use]
    pub const fn new(config: DiffEngineStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
