//! Module codebase_intelligence::quantization::quantization_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizationCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QuantizationCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QuantizationCacheUnit {
    config: QuantizationCacheConfig,
    active: bool,
}

impl QuantizationCacheUnit {
    #[must_use]
    pub const fn new(config: QuantizationCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
