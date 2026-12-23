//! Module browser_subagent::actions::actions_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsValidatorUnit {
    config: ActionsValidatorConfig,
    active: bool,
}

impl ActionsValidatorUnit {
    #[must_use]
    pub const fn new(config: ActionsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
