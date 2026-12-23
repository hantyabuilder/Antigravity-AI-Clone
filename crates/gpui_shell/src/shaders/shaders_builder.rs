//! Module gpui_shell::shaders::shaders_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersBuilderUnit {
    config: ShadersBuilderConfig,
    active: bool,
}

impl ShadersBuilderUnit {
    #[must_use]
    pub const fn new(config: ShadersBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
