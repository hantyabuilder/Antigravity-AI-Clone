//! Module gpui_shell::renderer::renderer_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererMetricsUnit {
    config: RendererMetricsConfig,
    active: bool,
}

impl RendererMetricsUnit {
    #[must_use]
    pub const fn new(config: RendererMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
