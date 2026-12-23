//! Module llm_router::streaming::chunk_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChunkMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChunkMetricsUnit {
    config: ChunkMetricsConfig,
    active: bool,
}

impl ChunkMetricsUnit {
    #[must_use]
    pub const fn new(config: ChunkMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
