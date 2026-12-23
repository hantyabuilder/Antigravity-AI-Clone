//! Module editor_core::multibuffer::row_mapping.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowMappingConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RowMappingConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RowMappingUnit {
    config: RowMappingConfig,
    active: bool,
}

impl RowMappingUnit {
    #[must_use]
    pub const fn new(config: RowMappingConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
