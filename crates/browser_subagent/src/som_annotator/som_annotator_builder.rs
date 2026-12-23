//! Module browser_subagent::som_annotator::som_annotator_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorBuilderUnit {
    config: SomAnnotatorBuilderConfig,
    active: bool,
}

impl SomAnnotatorBuilderUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
