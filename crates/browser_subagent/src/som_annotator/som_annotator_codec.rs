//! Module browser_subagent::som_annotator::som_annotator_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorCodecUnit {
    config: SomAnnotatorCodecConfig,
    active: bool,
}

impl SomAnnotatorCodecUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
