//! Module lsp_client::lifecycle::lifecycle_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleValidatorUnit {
    config: LifecycleValidatorConfig,
    active: bool,
}

impl LifecycleValidatorUnit {
    #[must_use]
    pub const fn new(config: LifecycleValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
