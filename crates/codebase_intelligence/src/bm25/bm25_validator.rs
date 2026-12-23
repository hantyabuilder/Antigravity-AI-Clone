//! Module codebase_intelligence::bm25::bm25_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25ValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25ValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25ValidatorUnit {
    config: Bm25ValidatorConfig,
    active: bool,
}

impl Bm25ValidatorUnit {
    #[must_use]
    pub const fn new(config: Bm25ValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
