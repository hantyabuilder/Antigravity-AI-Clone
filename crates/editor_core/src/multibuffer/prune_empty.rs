//! Module editor_core::multibuffer::prune_empty.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PruneEmptyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PruneEmptyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PruneEmptyUnit {
    config: PruneEmptyConfig,
    active: bool,
}

impl PruneEmptyUnit {
    #[must_use]
    pub const fn new(config: PruneEmptyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
