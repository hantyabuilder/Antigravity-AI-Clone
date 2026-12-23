//! Module editor_core::layout_map::clip_behavior.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipBehaviorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ClipBehaviorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ClipBehaviorUnit {
    config: ClipBehaviorConfig,
    active: bool,
}

impl ClipBehaviorUnit {
    #[must_use]
    pub const fn new(config: ClipBehaviorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
