//! Module terminal_pty::hang_detector::hang_detector_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HangDetectorValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HangDetectorValidatorUnit {
    config: HangDetectorValidatorConfig,
    active: bool,
}

impl HangDetectorValidatorUnit {
    #[must_use]
    pub const fn new(config: HangDetectorValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
