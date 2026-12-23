//! Module editor_core::encoding::error_map.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorMapConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ErrorMapConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ErrorMapUnit {
    config: ErrorMapConfig,
    active: bool,
}

impl ErrorMapUnit {
    #[must_use]
    pub const fn new(config: ErrorMapConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
