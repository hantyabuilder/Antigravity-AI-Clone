//! Module terminal_pty::hang_detector::hang_detector_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HangDetectorSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HangDetectorSchedulerUnit {
    config: HangDetectorSchedulerConfig,
    active: bool,
}

impl HangDetectorSchedulerUnit {
    #[must_use]
    pub const fn new(config: HangDetectorSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
