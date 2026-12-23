//! Module browser_subagent::ax_tree::ax_tree_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeValidatorUnit {
    config: AxTreeValidatorConfig,
    active: bool,
}

impl AxTreeValidatorUnit {
    #[must_use]
    pub const fn new(config: AxTreeValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
