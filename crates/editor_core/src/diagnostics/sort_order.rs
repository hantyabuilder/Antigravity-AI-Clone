//! Module editor_core::diagnostics::sort_order.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortOrderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SortOrderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SortOrderUnit {
    config: SortOrderConfig,
    active: bool,
}

impl SortOrderUnit {
    #[must_use]
    pub const fn new(config: SortOrderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
