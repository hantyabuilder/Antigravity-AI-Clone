//! Module llm_router::gemini::function_decls.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionDeclsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FunctionDeclsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FunctionDeclsUnit {
    config: FunctionDeclsConfig,
    active: bool,
}

impl FunctionDeclsUnit {
    #[must_use]
    pub const fn new(config: FunctionDeclsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
