//! Module lsp_client::navigation::navigation_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationCodecUnit {
    config: NavigationCodecConfig,
    active: bool,
}

impl NavigationCodecUnit {
    #[must_use]
    pub const fn new(config: NavigationCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
