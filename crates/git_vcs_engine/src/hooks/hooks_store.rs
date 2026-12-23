//! Module git_vcs_engine::hooks::hooks_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HooksStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HooksStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HooksStoreUnit {
    config: HooksStoreConfig,
    active: bool,
}

impl HooksStoreUnit {
    #[must_use]
    pub const fn new(config: HooksStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
