//! Module editor_core::treesitter::input_adapter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputAdapterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputAdapterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputAdapterUnit {
    config: InputAdapterConfig,
    active: bool,
}

impl InputAdapterUnit {
    #[must_use]
    pub const fn new(config: InputAdapterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
