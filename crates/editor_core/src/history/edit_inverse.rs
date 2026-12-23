//! Module editor_core::history::edit_inverse.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditInverseConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EditInverseConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EditInverseUnit {
    config: EditInverseConfig,
    active: bool,
}

impl EditInverseUnit {
    #[must_use]
    pub const fn new(config: EditInverseConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
