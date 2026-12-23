//! Module llm_router::llamacpp::embedding_req.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingReqConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EmbeddingReqConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EmbeddingReqUnit {
    config: EmbeddingReqConfig,
    active: bool,
}

impl EmbeddingReqUnit {
    #[must_use]
    pub const fn new(config: EmbeddingReqConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
