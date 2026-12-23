//! Module codebase_intelligence::pagerank::pagerank_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankValidatorUnit {
    config: PagerankValidatorConfig,
    active: bool,
}

impl PagerankValidatorUnit {
    #[must_use]
    pub const fn new(config: PagerankValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
