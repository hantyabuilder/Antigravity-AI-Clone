//! Module editor_core::ghost_text::dismiss.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DismissConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DismissConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DismissUnit {
    config: DismissConfig,
    active: bool,
}

impl DismissUnit {
    #[must_use]
    pub const fn new(config: DismissConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
