//! Module lsp_client::completion::completion_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionSchedulerUnit {
    config: CompletionSchedulerConfig,
    active: bool,
}

impl CompletionSchedulerUnit {
    #[must_use]
    pub const fn new(config: CompletionSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
