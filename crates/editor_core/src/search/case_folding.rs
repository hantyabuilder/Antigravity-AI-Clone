//! Module editor_core::search::case_folding.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseFoldingConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CaseFoldingConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CaseFoldingUnit {
    config: CaseFoldingConfig,
    active: bool,
}

impl CaseFoldingUnit {
    #[must_use]
    pub const fn new(config: CaseFoldingConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
