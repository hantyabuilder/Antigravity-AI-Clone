//! Module lsp_client::lifecycle::lifecycle_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleBuilderUnit {
    config: LifecycleBuilderConfig,
    active: bool,
}

impl LifecycleBuilderUnit {
    #[must_use]
    pub const fn new(config: LifecycleBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
