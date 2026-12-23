//! Module llm_router::openai::function_calling.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FunctionCallingConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FunctionCallingConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FunctionCallingUnit {
    config: FunctionCallingConfig,
    active: bool,
}

impl FunctionCallingUnit {
    #[must_use]
    pub const fn new(config: FunctionCallingConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
