//! Module codebase_intelligence::symbol_graph::symbol_graph_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphValidatorUnit {
    config: SymbolGraphValidatorConfig,
    active: bool,
}

impl SymbolGraphValidatorUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
