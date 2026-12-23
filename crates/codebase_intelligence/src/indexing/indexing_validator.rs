//! Module codebase_intelligence::indexing::indexing_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexingValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndexingValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndexingValidatorUnit {
    config: IndexingValidatorConfig,
    active: bool,
}

impl IndexingValidatorUnit {
    #[must_use]
    pub const fn new(config: IndexingValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
