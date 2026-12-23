//! Module gpui_shell::panels::panels_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsIndexerUnit {
    config: PanelsIndexerConfig,
    active: bool,
}

impl PanelsIndexerUnit {
    #[must_use]
    pub const fn new(config: PanelsIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
