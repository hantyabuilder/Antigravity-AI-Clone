//! Module gpui_shell::panels::panels_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsCodecUnit {
    config: PanelsCodecConfig,
    active: bool,
}

impl PanelsCodecUnit {
    #[must_use]
    pub const fn new(config: PanelsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
