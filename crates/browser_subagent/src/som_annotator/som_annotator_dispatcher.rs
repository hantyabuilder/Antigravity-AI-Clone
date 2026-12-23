//! Module browser_subagent::som_annotator::som_annotator_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorDispatcherUnit {
    config: SomAnnotatorDispatcherConfig,
    active: bool,
}

impl SomAnnotatorDispatcherUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
