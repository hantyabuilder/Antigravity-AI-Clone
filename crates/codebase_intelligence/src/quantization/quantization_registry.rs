//! Module codebase_intelligence::quantization::quantization_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationRegistryUnit {
    config: QuantizationRegistryConfig,
    active: bool,
}

impl QuantizationRegistryUnit {
    #[must_use]
    pub const fn new(config: QuantizationRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
