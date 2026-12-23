//! Module editor_core::syntax::semantic_tokens.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticTokensConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SemanticTokensConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SemanticTokensUnit {
    config: SemanticTokensConfig,
    active: bool,
}

impl SemanticTokensUnit {
    #[must_use]
    pub const fn new(config: SemanticTokensConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
