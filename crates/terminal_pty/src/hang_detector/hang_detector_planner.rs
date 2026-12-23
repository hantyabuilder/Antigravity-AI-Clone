//! Module terminal_pty::hang_detector::hang_detector_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HangDetectorPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HangDetectorPlannerUnit {
    config: HangDetectorPlannerConfig,
    active: bool,
}

impl HangDetectorPlannerUnit {
    #[must_use]
    pub const fn new(config: HangDetectorPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
