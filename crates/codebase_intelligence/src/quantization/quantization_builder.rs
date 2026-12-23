//! Module codebase_intelligence::quantization::quantization_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationBuilderUnit {
    config: QuantizationBuilderConfig,
    active: bool,
}

impl QuantizationBuilderUnit {
    #[must_use]
    pub const fn new(config: QuantizationBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
