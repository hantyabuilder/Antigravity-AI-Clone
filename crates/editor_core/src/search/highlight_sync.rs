//! Module editor_core::search::highlight_sync.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightSyncConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HighlightSyncConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HighlightSyncUnit {
    config: HighlightSyncConfig,
    active: bool,
}

impl HighlightSyncUnit {
    #[must_use]
    pub const fn new(config: HighlightSyncConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
