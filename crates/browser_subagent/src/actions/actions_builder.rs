//! Module browser_subagent::actions::actions_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsBuilderUnit {
    config: ActionsBuilderConfig,
    active: bool,
}

impl ActionsBuilderUnit {
    #[must_use]
    pub const fn new(config: ActionsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
