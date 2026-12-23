//! Module browser_subagent::network::network_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkValidatorUnit {
    config: NetworkValidatorConfig,
    active: bool,
}

impl NetworkValidatorUnit {
    #[must_use]
    pub const fn new(config: NetworkValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
