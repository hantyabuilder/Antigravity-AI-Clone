//! Module editor_core::ghost_text::accept_all.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptAllConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AcceptAllConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AcceptAllUnit {
    config: AcceptAllConfig,
    active: bool,
}

impl AcceptAllUnit {
    #[must_use]
    pub const fn new(config: AcceptAllConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
