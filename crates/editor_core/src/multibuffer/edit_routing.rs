//! Module editor_core::multibuffer::edit_routing.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditRoutingConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EditRoutingConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EditRoutingUnit {
    config: EditRoutingConfig,
    active: bool,
}

impl EditRoutingUnit {
    #[must_use]
    pub const fn new(config: EditRoutingConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
