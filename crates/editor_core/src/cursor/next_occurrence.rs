//! Module editor_core::cursor::next_occurrence.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextOccurrenceConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NextOccurrenceConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NextOccurrenceUnit {
    config: NextOccurrenceConfig,
    active: bool,
}

impl NextOccurrenceUnit {
    #[must_use]
    pub const fn new(config: NextOccurrenceConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
