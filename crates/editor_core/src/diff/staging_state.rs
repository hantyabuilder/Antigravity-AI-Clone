//! Module editor_core::diff::staging_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagingStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StagingStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StagingStateUnit {
    config: StagingStateConfig,
    active: bool,
}

impl StagingStateUnit {
    #[must_use]
    pub const fn new(config: StagingStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
