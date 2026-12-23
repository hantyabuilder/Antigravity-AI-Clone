//! Module editor_core::btree::edit.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EditConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EditUnit {
    config: EditConfig,
    active: bool,
}

impl EditUnit {
    #[must_use]
    pub const fn new(config: EditConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
