//! Module terminal_pty::osc133::osc133_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133ValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133ValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133ValidatorUnit {
    config: Osc133ValidatorConfig,
    active: bool,
}

impl Osc133ValidatorUnit {
    #[must_use]
    pub const fn new(config: Osc133ValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
