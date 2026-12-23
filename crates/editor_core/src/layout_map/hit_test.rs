//! Module editor_core::layout_map::hit_test.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HitTestConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HitTestConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HitTestUnit {
    config: HitTestConfig,
    active: bool,
}

impl HitTestUnit {
    #[must_use]
    pub const fn new(config: HitTestConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
