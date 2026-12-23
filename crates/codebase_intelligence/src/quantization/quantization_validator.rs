//! Module codebase_intelligence::quantization::quantization_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationValidatorUnit {
    config: QuantizationValidatorConfig,
    active: bool,
}

impl QuantizationValidatorUnit {
    #[must_use]
    pub const fn new(config: QuantizationValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
