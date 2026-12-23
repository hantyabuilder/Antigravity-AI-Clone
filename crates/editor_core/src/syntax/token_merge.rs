//! Module editor_core::syntax::token_merge.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenMergeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TokenMergeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TokenMergeUnit {
    config: TokenMergeConfig,
    active: bool,
}

impl TokenMergeUnit {
    #[must_use]
    pub const fn new(config: TokenMergeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
