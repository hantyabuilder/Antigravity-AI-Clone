//! Module editor_core::multibuffer::buffer_header.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BufferHeaderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BufferHeaderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BufferHeaderUnit {
    config: BufferHeaderConfig,
    active: bool,
}

impl BufferHeaderUnit {
    #[must_use]
    pub const fn new(config: BufferHeaderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
