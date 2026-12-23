//! Module browser_subagent::actions::actions_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsRegistryUnit {
    config: ActionsRegistryConfig,
    active: bool,
}

impl ActionsRegistryUnit {
    #[must_use]
    pub const fn new(config: ActionsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
