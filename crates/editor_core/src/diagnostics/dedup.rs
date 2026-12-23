//! Module editor_core::diagnostics::dedup.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DedupConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DedupConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DedupUnit {
    config: DedupConfig,
    active: bool,
}

impl DedupUnit {
    #[must_use]
    pub const fn new(config: DedupConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
