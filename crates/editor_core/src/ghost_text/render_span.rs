//! Module editor_core::ghost_text::render_span.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderSpanConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderSpanConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderSpanUnit {
    config: RenderSpanConfig,
    active: bool,
}

impl RenderSpanUnit {
    #[must_use]
    pub const fn new(config: RenderSpanConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
