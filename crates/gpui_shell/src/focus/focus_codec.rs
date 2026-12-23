//! Module gpui_shell::focus::focus_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusCodecUnit {
    config: FocusCodecConfig,
    active: bool,
}

impl FocusCodecUnit {
    #[must_use]
    pub const fn new(config: FocusCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
