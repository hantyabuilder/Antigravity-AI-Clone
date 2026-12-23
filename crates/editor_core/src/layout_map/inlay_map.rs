//! Module editor_core::layout_map::inlay_map.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlayMapConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InlayMapConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InlayMapUnit {
    config: InlayMapConfig,
    active: bool,
}

impl InlayMapUnit {
    #[must_use]
    pub const fn new(config: InlayMapConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
