//! Module editor_core::gutter::relative_number.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelativeNumberConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RelativeNumberConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RelativeNumberUnit {
    config: RelativeNumberConfig,
    active: bool,
}

impl RelativeNumberUnit {
    #[must_use]
    pub const fn new(config: RelativeNumberConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
