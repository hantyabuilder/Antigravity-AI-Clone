//! Module editor_core::selection::invert_direction.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvertDirectionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InvertDirectionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InvertDirectionUnit {
    config: InvertDirectionConfig,
    active: bool,
}

impl InvertDirectionUnit {
    #[must_use]
    pub const fn new(config: InvertDirectionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
