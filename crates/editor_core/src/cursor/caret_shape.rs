//! Module editor_core::cursor::caret_shape.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaretShapeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CaretShapeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CaretShapeUnit {
    config: CaretShapeConfig,
    active: bool,
}

impl CaretShapeUnit {
    #[must_use]
    pub const fn new(config: CaretShapeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
