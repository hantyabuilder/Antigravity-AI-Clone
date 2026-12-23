//! Module editor_core::syntax::predicate_eval.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PredicateEvalConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PredicateEvalConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PredicateEvalUnit {
    config: PredicateEvalConfig,
    active: bool,
}

impl PredicateEvalUnit {
    #[must_use]
    pub const fn new(config: PredicateEvalConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
