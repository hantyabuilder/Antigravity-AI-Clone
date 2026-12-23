//! Module editor_core::syntax::layer_index.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerIndexConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LayerIndexConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LayerIndexUnit {
    config: LayerIndexConfig,
    active: bool,
}

impl LayerIndexUnit {
    #[must_use]
    pub const fn new(config: LayerIndexConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
