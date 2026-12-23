//! Module codebase_intelligence::symbol_graph::symbol_graph_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphRouterUnit {
    config: SymbolGraphRouterConfig,
    active: bool,
}

impl SymbolGraphRouterUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
