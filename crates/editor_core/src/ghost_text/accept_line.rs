//! Module editor_core::ghost_text::accept_line.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptLineConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AcceptLineConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AcceptLineUnit {
    config: AcceptLineConfig,
    active: bool,
}

impl AcceptLineUnit {
    #[must_use]
    pub const fn new(config: AcceptLineConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
