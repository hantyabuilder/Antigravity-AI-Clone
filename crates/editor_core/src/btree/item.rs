//! Module editor_core::btree::item.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ItemConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ItemUnit {
    config: ItemConfig,
    active: bool,
}

impl ItemUnit {
    #[must_use]
    pub const fn new(config: ItemConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
