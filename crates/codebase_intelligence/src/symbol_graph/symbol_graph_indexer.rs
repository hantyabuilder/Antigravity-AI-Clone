//! Module codebase_intelligence::symbol_graph::symbol_graph_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphIndexerUnit {
    config: SymbolGraphIndexerConfig,
    active: bool,
}

impl SymbolGraphIndexerUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
