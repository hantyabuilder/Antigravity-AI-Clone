//! Module editor_core::ghost_text::telemetry_event.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetryEventConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TelemetryEventConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TelemetryEventUnit {
    config: TelemetryEventConfig,
    active: bool,
}

impl TelemetryEventUnit {
    #[must_use]
    pub const fn new(config: TelemetryEventConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
