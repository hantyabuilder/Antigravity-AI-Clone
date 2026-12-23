//! Module codebase_intelligence::quantization::quantization_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationConfigUnit {
    config: QuantizationConfigConfig,
    active: bool,
}

impl QuantizationConfigUnit {
    #[must_use]
    pub const fn new(config: QuantizationConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
