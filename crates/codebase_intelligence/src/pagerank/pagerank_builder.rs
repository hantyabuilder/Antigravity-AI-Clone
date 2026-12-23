//! Module codebase_intelligence::pagerank::pagerank_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankBuilderUnit {
    config: PagerankBuilderConfig,
    active: bool,
}

impl PagerankBuilderUnit {
    #[must_use]
    pub const fn new(config: PagerankBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
