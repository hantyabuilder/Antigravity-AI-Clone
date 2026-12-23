//! Module git_vcs_engine::hooks::hooks_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HooksBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HooksBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HooksBuilderUnit {
    config: HooksBuilderConfig,
    active: bool,
}

impl HooksBuilderUnit {
    #[must_use]
    pub const fn new(config: HooksBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
