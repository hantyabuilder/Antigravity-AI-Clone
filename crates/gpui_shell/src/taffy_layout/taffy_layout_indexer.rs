//! Module gpui_shell::taffy_layout::taffy_layout_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutIndexerUnit {
    config: TaffyLayoutIndexerConfig,
    active: bool,
}

impl TaffyLayoutIndexerUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
