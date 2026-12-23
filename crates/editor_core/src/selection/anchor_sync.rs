//! Module editor_core::selection::anchor_sync.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorSyncConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AnchorSyncConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AnchorSyncUnit {
    config: AnchorSyncConfig,
    active: bool,
}

impl AnchorSyncUnit {
    #[must_use]
    pub const fn new(config: AnchorSyncConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
