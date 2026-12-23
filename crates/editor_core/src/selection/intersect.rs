//! Module editor_core::selection::intersect.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntersectConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IntersectConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IntersectUnit {
    config: IntersectConfig,
    active: bool,
}

impl IntersectUnit {
    #[must_use]
    pub const fn new(config: IntersectConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
