//! Module browser_subagent::som_annotator::som_annotator_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorStateUnit {
    config: SomAnnotatorStateConfig,
    active: bool,
}

impl SomAnnotatorStateUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
