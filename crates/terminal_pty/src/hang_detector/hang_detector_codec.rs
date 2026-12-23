//! Module terminal_pty::hang_detector::hang_detector_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HangDetectorCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HangDetectorCodecUnit {
    config: HangDetectorCodecConfig,
    active: bool,
}

impl HangDetectorCodecUnit {
    #[must_use]
    pub const fn new(config: HangDetectorCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
