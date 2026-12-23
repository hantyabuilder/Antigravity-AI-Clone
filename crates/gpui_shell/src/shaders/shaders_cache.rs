//! Module gpui_shell::shaders::shaders_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersCacheUnit {
    config: ShadersCacheConfig,
    active: bool,
}

impl ShadersCacheUnit {
    #[must_use]
    pub const fn new(config: ShadersCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
