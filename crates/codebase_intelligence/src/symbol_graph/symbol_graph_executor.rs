//! Module codebase_intelligence::symbol_graph::symbol_graph_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphExecutorUnit {
    config: SymbolGraphExecutorConfig,
    active: bool,
}

impl SymbolGraphExecutorUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
