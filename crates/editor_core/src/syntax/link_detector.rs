//! Module editor_core::syntax::link_detector.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkDetectorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LinkDetectorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LinkDetectorUnit {
    config: LinkDetectorConfig,
    active: bool,
}

impl LinkDetectorUnit {
    #[must_use]
    pub const fn new(config: LinkDetectorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
