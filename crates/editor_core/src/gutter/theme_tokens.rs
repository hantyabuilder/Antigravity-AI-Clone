//! Module editor_core::gutter::theme_tokens.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeTokensConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeTokensConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeTokensUnit {
    config: ThemeTokensConfig,
    active: bool,
}

impl ThemeTokensUnit {
    #[must_use]
    pub const fn new(config: ThemeTokensConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
