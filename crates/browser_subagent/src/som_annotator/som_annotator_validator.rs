//! Module browser_subagent::som_annotator::som_annotator_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorValidatorUnit {
    config: SomAnnotatorValidatorConfig,
    active: bool,
}

impl SomAnnotatorValidatorUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
