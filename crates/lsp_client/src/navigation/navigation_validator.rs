//! Module lsp_client::navigation::navigation_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationValidatorUnit {
    config: NavigationValidatorConfig,
    active: bool,
}

impl NavigationValidatorUnit {
    #[must_use]
    pub const fn new(config: NavigationValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
