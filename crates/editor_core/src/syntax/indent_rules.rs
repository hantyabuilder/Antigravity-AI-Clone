//! Module editor_core::syntax::indent_rules.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndentRulesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndentRulesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndentRulesUnit {
    config: IndentRulesConfig,
    active: bool,
}

impl IndentRulesUnit {
    #[must_use]
    pub const fn new(config: IndentRulesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
