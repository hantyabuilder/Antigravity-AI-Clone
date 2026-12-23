//! Module editor_core::history::persist_log.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistLogConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PersistLogConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PersistLogUnit {
    config: PersistLogConfig,
    active: bool,
}

impl PersistLogUnit {
    #[must_use]
    pub const fn new(config: PersistLogConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
