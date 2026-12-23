//! Module editor_core::syntax::concealment.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConcealmentConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ConcealmentConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ConcealmentUnit {
    config: ConcealmentConfig,
    active: bool,
}

impl ConcealmentUnit {
    #[must_use]
    pub const fn new(config: ConcealmentConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
