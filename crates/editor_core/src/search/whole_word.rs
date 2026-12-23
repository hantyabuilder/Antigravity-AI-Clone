//! Module editor_core::search::whole_word.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WholeWordConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WholeWordConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WholeWordUnit {
    config: WholeWordConfig,
    active: bool,
}

impl WholeWordUnit {
    #[must_use]
    pub const fn new(config: WholeWordConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
