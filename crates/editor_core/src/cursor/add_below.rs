//! Module editor_core::cursor::add_below.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddBelowConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AddBelowConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AddBelowUnit {
    config: AddBelowConfig,
    active: bool,
}

impl AddBelowUnit {
    #[must_use]
    pub const fn new(config: AddBelowConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
