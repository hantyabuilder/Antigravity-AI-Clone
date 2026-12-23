//! Module terminal_pty::hang_detector::hang_detector_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HangDetectorStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HangDetectorStateUnit {
    config: HangDetectorStateConfig,
    active: bool,
}

impl HangDetectorStateUnit {
    #[must_use]
    pub const fn new(config: HangDetectorStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
