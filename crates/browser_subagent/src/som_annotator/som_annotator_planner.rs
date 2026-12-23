//! Module browser_subagent::som_annotator::som_annotator_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorPlannerUnit {
    config: SomAnnotatorPlannerConfig,
    active: bool,
}

impl SomAnnotatorPlannerUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
