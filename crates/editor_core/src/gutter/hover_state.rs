//! Module editor_core::gutter::hover_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HoverStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HoverStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HoverStateUnit {
    config: HoverStateConfig,
    active: bool,
}

impl HoverStateUnit {
    #[must_use]
    pub const fn new(config: HoverStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
