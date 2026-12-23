//! Module codebase_intelligence::bm25::bm25_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25RegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25RegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25RegistryUnit {
    config: Bm25RegistryConfig,
    active: bool,
}

impl Bm25RegistryUnit {
    #[must_use]
    pub const fn new(config: Bm25RegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
