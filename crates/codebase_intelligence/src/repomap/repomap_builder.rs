//! Module codebase_intelligence::repomap::repomap_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapBuilderUnit {
    config: RepomapBuilderConfig,
    active: bool,
}

impl RepomapBuilderUnit {
    #[must_use]
    pub const fn new(config: RepomapBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
