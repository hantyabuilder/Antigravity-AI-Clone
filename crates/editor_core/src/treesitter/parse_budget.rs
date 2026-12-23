//! Module editor_core::treesitter::parse_budget.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseBudgetConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ParseBudgetConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ParseBudgetUnit {
    config: ParseBudgetConfig,
    active: bool,
}

impl ParseBudgetUnit {
    #[must_use]
    pub const fn new(config: ParseBudgetConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
