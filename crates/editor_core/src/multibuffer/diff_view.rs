//! Module editor_core::multibuffer::diff_view.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffViewConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffViewConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffViewUnit {
    config: DiffViewConfig,
    active: bool,
}

impl DiffViewUnit {
    #[must_use]
    pub const fn new(config: DiffViewConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
