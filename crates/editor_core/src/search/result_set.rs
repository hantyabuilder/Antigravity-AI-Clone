//! Module editor_core::search::result_set.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultSetConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ResultSetConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ResultSetUnit {
    config: ResultSetConfig,
    active: bool,
}

impl ResultSetUnit {
    #[must_use]
    pub const fn new(config: ResultSetConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
