//! Module git_vcs_engine::hooks::hooks_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HooksConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HooksConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HooksConfigUnit {
    config: HooksConfigConfig,
    active: bool,
}

impl HooksConfigUnit {
    #[must_use]
    pub const fn new(config: HooksConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
