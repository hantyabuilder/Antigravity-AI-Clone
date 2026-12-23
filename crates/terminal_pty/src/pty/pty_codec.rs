//! Module terminal_pty::pty::pty_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PtyCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PtyCodecUnit {
    config: PtyCodecConfig,
    active: bool,
}

impl PtyCodecUnit {
    #[must_use]
    pub const fn new(config: PtyCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
