//! Module editor_core::syntax::grammar_loader.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrammarLoaderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GrammarLoaderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GrammarLoaderUnit {
    config: GrammarLoaderConfig,
    active: bool,
}

impl GrammarLoaderUnit {
    #[must_use]
    pub const fn new(config: GrammarLoaderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
