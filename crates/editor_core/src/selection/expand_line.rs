//! Module editor_core::selection::expand_line.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpandLineConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ExpandLineConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ExpandLineUnit {
    config: ExpandLineConfig,
    active: bool,
}

impl ExpandLineUnit {
    #[must_use]
    pub const fn new(config: ExpandLineConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
