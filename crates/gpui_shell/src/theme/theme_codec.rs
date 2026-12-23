//! Module gpui_shell::theme::theme_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeCodecUnit {
    config: ThemeCodecConfig,
    active: bool,
}

impl ThemeCodecUnit {
    #[must_use]
    pub const fn new(config: ThemeCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
