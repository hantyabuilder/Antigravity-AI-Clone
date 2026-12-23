//! Module gpui_shell::input::input_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputIndexerUnit {
    config: InputIndexerConfig,
    active: bool,
}

impl InputIndexerUnit {
    #[must_use]
    pub const fn new(config: InputIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
