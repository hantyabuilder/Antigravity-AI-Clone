//! Module codebase_intelligence::symbol_graph::symbol_graph_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphBuilderUnit {
    config: SymbolGraphBuilderConfig,
    active: bool,
}

impl SymbolGraphBuilderUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
