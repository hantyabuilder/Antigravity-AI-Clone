//! Module gpui_shell::shaders::shaders_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersExecutorUnit {
    config: ShadersExecutorConfig,
    active: bool,
}

impl ShadersExecutorUnit {
    #[must_use]
    pub const fn new(config: ShadersExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
