//! Module editor_core::btree::from_iter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FromIterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FromIterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FromIterUnit {
    config: FromIterConfig,
    active: bool,
}

impl FromIterUnit {
    #[must_use]
    pub const fn new(config: FromIterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
