//! Module editor_core::syntax::query_compiler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryCompilerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QueryCompilerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QueryCompilerUnit {
    config: QueryCompilerConfig,
    active: bool,
}

impl QueryCompilerUnit {
    #[must_use]
    pub const fn new(config: QueryCompilerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
