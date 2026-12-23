//! Module editor_core::multibuffer::collection.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CollectionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CollectionUnit {
    config: CollectionConfig,
    active: bool,
}

impl CollectionUnit {
    #[must_use]
    pub const fn new(config: CollectionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
