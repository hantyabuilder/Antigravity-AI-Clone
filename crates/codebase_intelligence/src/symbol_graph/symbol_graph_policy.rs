//! Module codebase_intelligence::symbol_graph::symbol_graph_policy.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphPolicyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SymbolGraphPolicyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SymbolGraphPolicyUnit {
    config: SymbolGraphPolicyConfig,
    active: bool,
}

impl SymbolGraphPolicyUnit {
    #[must_use]
    pub const fn new(config: SymbolGraphPolicyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
