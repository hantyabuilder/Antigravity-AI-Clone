//! Module editor_core::syntax::rainbow_brackets.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RainbowBracketsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RainbowBracketsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RainbowBracketsUnit {
    config: RainbowBracketsConfig,
    active: bool,
}

impl RainbowBracketsUnit {
    #[must_use]
    pub const fn new(config: RainbowBracketsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
