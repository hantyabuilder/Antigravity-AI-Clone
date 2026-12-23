//! Module terminal_pty::hang_detector::hang_detector_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HangDetectorParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HangDetectorParserUnit {
    config: HangDetectorParserConfig,
    active: bool,
}

impl HangDetectorParserUnit {
    #[must_use]
    pub const fn new(config: HangDetectorParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
