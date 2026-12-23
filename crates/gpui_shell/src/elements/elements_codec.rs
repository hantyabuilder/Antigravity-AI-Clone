//! Module gpui_shell::elements::elements_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsCodecUnit {
    config: ElementsCodecConfig,
    active: bool,
}

impl ElementsCodecUnit {
    #[must_use]
    pub const fn new(config: ElementsCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
