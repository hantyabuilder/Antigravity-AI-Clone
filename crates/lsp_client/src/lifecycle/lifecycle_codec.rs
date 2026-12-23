//! Module lsp_client::lifecycle::lifecycle_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleCodecUnit {
    config: LifecycleCodecConfig,
    active: bool,
}

impl LifecycleCodecUnit {
    #[must_use]
    pub const fn new(config: LifecycleCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
