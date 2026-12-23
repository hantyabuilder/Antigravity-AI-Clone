//! Module editor_core::encoding::latin1_fallback.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Latin1FallbackConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Latin1FallbackConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Latin1FallbackUnit {
    config: Latin1FallbackConfig,
    active: bool,
}

impl Latin1FallbackUnit {
    #[must_use]
    pub const fn new(config: Latin1FallbackConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
