//! Module editor_core::syntax::range_query.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RangeQueryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RangeQueryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RangeQueryUnit {
    config: RangeQueryConfig,
    active: bool,
}

impl RangeQueryUnit {
    #[must_use]
    pub const fn new(config: RangeQueryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
