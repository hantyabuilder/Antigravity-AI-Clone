//! Module terminal_pty::multiplexer::multiplexer_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiplexerParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiplexerParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiplexerParserUnit {
    config: MultiplexerParserConfig,
    active: bool,
}

impl MultiplexerParserUnit {
    #[must_use]
    pub const fn new(config: MultiplexerParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
