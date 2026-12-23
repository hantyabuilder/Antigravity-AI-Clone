//! Module editor_core::treesitter::grammar_abi.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrammarAbiConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GrammarAbiConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GrammarAbiUnit {
    config: GrammarAbiConfig,
    active: bool,
}

impl GrammarAbiUnit {
    #[must_use]
    pub const fn new(config: GrammarAbiConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
