//! Module terminal_pty::pty::pty_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyParserUnit {
    config: PtyParserConfig,
    active: bool,
}

impl PtyParserUnit {
    #[must_use]
    pub const fn new(config: PtyParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
