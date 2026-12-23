//! Module gpui_shell::shaders::shaders_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersRouterUnit {
    config: ShadersRouterConfig,
    active: bool,
}

impl ShadersRouterUnit {
    #[must_use]
    pub const fn new(config: ShadersRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
