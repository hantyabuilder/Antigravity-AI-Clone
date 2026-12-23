//! Module editor_core::gutter::breakpoint.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreakpointConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for BreakpointConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct BreakpointUnit {
    config: BreakpointConfig,
    active: bool,
}

impl BreakpointUnit {
    #[must_use]
    pub const fn new(config: BreakpointConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
