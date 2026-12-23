//! Module editor_core::selection::rectangular.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RectangularConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RectangularConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RectangularUnit {
    config: RectangularConfig,
    active: bool,
}

impl RectangularUnit {
    #[must_use]
    pub const fn new(config: RectangularConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
