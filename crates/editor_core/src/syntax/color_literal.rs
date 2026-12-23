//! Module editor_core::syntax::color_literal.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorLiteralConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ColorLiteralConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ColorLiteralUnit {
    config: ColorLiteralConfig,
    active: bool,
}

impl ColorLiteralUnit {
    #[must_use]
    pub const fn new(config: ColorLiteralConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
