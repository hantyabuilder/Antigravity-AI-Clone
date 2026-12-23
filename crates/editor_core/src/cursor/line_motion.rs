//! Module editor_core::cursor::line_motion.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineMotionConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LineMotionConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LineMotionUnit {
    config: LineMotionConfig,
    active: bool,
}

impl LineMotionUnit {
    #[must_use]
    pub const fn new(config: LineMotionConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
