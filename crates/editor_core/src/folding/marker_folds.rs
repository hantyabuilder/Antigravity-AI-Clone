//! Module editor_core::folding::marker_folds.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkerFoldsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkerFoldsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkerFoldsUnit {
    config: MarkerFoldsConfig,
    active: bool,
}

impl MarkerFoldsUnit {
    #[must_use]
    pub const fn new(config: MarkerFoldsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
