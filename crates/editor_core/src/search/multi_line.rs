//! Module editor_core::search::multi_line.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiLineConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiLineConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiLineUnit {
    config: MultiLineConfig,
    active: bool,
}

impl MultiLineUnit {
    #[must_use]
    pub const fn new(config: MultiLineConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
