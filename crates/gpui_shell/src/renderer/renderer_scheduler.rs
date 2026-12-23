//! Module gpui_shell::renderer::renderer_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererSchedulerUnit {
    config: RendererSchedulerConfig,
    active: bool,
}

impl RendererSchedulerUnit {
    #[must_use]
    pub const fn new(config: RendererSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
