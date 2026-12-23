//! Module terminal_pty::hang_detector::hang_detector_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HangDetectorExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HangDetectorExecutorUnit {
    config: HangDetectorExecutorConfig,
    active: bool,
}

impl HangDetectorExecutorUnit {
    #[must_use]
    pub const fn new(config: HangDetectorExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
