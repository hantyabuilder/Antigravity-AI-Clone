//! Module codebase_intelligence::symbol_graph::symbol_graph_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphRegistryUnit {
    config: SymbolGraphRegistryConfig,
    active: bool,
}

impl SymbolGraphRegistryUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
