//! Module codebase_intelligence::quantization::quantization_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationStoreUnit {
    config: QuantizationStoreConfig,
    active: bool,
}

impl QuantizationStoreUnit {
    #[must_use]
    pub const fn new(config: QuantizationStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
