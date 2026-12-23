//! Module editor_core::layout_map::pixel_convert.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PixelConvertConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PixelConvertConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PixelConvertUnit {
    config: PixelConvertConfig,
    active: bool,
}

impl PixelConvertUnit {
    #[must_use]
    pub const fn new(config: PixelConvertConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
