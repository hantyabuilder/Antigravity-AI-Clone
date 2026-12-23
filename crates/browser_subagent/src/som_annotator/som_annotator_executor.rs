//! Module browser_subagent::som_annotator::som_annotator_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomAnnotatorExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SomAnnotatorExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SomAnnotatorExecutorUnit {
    config: SomAnnotatorExecutorConfig,
    active: bool,
}

impl SomAnnotatorExecutorUnit {
    #[must_use]
    pub const fn new(config: SomAnnotatorExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
