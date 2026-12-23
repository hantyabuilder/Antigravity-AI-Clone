//! Module editor_core::folding::persist_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PersistStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PersistStateUnit {
    config: PersistStateConfig,
    active: bool,
}

impl PersistStateUnit {
    #[must_use]
    pub const fn new(config: PersistStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
