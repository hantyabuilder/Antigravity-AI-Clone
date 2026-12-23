//! Module browser_subagent::som_annotator::som_annotator_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorSchedulerUnit {
    config: SomAnnotatorSchedulerConfig,
    active: bool,
}

impl SomAnnotatorSchedulerUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
