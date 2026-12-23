//! Module editor_core::selection::clipboard_span.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipboardSpanConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ClipboardSpanConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ClipboardSpanUnit {
    config: ClipboardSpanConfig,
    active: bool,
}

impl ClipboardSpanUnit {
    #[must_use]
    pub const fn new(config: ClipboardSpanConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
