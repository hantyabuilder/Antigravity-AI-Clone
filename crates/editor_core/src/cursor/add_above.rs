//! Module editor_core::cursor::add_above.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddAboveConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AddAboveConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AddAboveUnit {
    config: AddAboveConfig,
    active: bool,
}

impl AddAboveUnit {
    #[must_use]
    pub const fn new(config: AddAboveConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
