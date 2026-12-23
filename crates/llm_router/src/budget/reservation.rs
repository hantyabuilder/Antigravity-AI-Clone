//! Module llm_router::budget::reservation.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReservationConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReservationConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReservationUnit {
    config: ReservationConfig,
    active: bool,
}

impl ReservationUnit {
    #[must_use]
    pub const fn new(config: ReservationConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
