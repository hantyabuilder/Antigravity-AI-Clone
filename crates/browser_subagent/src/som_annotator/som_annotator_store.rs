//! Module browser_subagent::som_annotator::som_annotator_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorStoreUnit {
    config: SomAnnotatorStoreConfig,
    active: bool,
}

impl SomAnnotatorStoreUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
