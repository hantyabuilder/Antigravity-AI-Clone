//! Module terminal_pty::grid::grid_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridCodecUnit {
    config: GridCodecConfig,
    active: bool,
}

impl GridCodecUnit {
    #[must_use]
    pub const fn new(config: GridCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
