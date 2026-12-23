//! Module editor_core::syntax::scope_stack.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeStackConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScopeStackConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScopeStackUnit {
    config: ScopeStackConfig,
    active: bool,
}

impl ScopeStackUnit {
    #[must_use]
    pub const fn new(config: ScopeStackConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
