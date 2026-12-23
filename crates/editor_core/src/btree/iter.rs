//! Module editor_core::btree::iter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IterUnit {
    config: IterConfig,
    active: bool,
}

impl IterUnit {
    #[must_use]
    pub const fn new(config: IterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
