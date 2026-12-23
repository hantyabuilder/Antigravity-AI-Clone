//! Module terminal_pty::hang_detector::hang_detector_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HangDetectorRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HangDetectorRegistryUnit {
    config: HangDetectorRegistryConfig,
    active: bool,
}

impl HangDetectorRegistryUnit {
    #[must_use]
    pub const fn new(config: HangDetectorRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
