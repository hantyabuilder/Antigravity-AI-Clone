//! Module terminal_pty::grid::grid_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridValidatorUnit {
    config: GridValidatorConfig,
    active: bool,
}

impl GridValidatorUnit {
    #[must_use]
    pub const fn new(config: GridValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
