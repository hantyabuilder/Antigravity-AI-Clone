//! Module codebase_intelligence::symbol_graph::symbol_graph_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphDispatcherUnit {
    config: SymbolGraphDispatcherConfig,
    active: bool,
}

impl SymbolGraphDispatcherUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
