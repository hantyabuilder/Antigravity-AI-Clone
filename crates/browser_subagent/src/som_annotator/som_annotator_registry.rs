//! Module browser_subagent::som_annotator::som_annotator_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorRegistryUnit {
    config: SomAnnotatorRegistryConfig,
    active: bool,
}

impl SomAnnotatorRegistryUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
