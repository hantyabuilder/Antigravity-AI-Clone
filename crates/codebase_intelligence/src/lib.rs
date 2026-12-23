//! Module codebase_intelligence::core::lib.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LibConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LibUnit {
    config: LibConfig,
    active: bool,
}

impl LibUnit {
    #[must_use]
    pub const fn new(config: LibConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
