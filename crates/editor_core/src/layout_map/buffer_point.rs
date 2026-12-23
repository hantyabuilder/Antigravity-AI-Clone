//! Module editor_core::layout_map::buffer_point.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BufferPointConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BufferPointConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BufferPointUnit {
    config: BufferPointConfig,
    active: bool,
}

impl BufferPointUnit {
    #[must_use]
    pub const fn new(config: BufferPointConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
