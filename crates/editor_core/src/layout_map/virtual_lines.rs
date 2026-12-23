//! Module editor_core::layout_map::virtual_lines.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualLinesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VirtualLinesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VirtualLinesUnit {
    config: VirtualLinesConfig,
    active: bool,
}

impl VirtualLinesUnit {
    #[must_use]
    pub const fn new(config: VirtualLinesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
