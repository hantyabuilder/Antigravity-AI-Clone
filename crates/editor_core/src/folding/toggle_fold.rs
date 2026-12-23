//! Module editor_core::folding::toggle_fold.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToggleFoldConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ToggleFoldConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ToggleFoldUnit {
    config: ToggleFoldConfig,
    active: bool,
}

impl ToggleFoldUnit {
    #[must_use]
    pub const fn new(config: ToggleFoldConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
