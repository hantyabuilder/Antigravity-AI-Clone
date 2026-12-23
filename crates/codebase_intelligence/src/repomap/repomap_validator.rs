//! Module codebase_intelligence::repomap::repomap_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapValidatorUnit {
    config: RepomapValidatorConfig,
    active: bool,
}

impl RepomapValidatorUnit {
    #[must_use]
    pub const fn new(config: RepomapValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
