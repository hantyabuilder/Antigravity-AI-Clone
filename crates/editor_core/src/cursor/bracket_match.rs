//! Module editor_core::cursor::bracket_match.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BracketMatchConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BracketMatchConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BracketMatchUnit {
    config: BracketMatchConfig,
    active: bool,
}

impl BracketMatchUnit {
    #[must_use]
    pub const fn new(config: BracketMatchConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
