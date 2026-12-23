//! Module codebase_intelligence::hybrid_search::hybrid_search_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchValidatorUnit {
    config: HybridSearchValidatorConfig,
    active: bool,
}

impl HybridSearchValidatorUnit {
    #[must_use]
    pub const fn new(config: HybridSearchValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
