//! Module gpui_shell::taffy_layout::taffy_layout_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutCodecUnit {
    config: TaffyLayoutCodecConfig,
    active: bool,
}

impl TaffyLayoutCodecUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
