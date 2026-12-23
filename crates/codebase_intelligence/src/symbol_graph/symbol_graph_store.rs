//! Module codebase_intelligence::symbol_graph::symbol_graph_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphStoreUnit {
    config: SymbolGraphStoreConfig,
    active: bool,
}

impl SymbolGraphStoreUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
