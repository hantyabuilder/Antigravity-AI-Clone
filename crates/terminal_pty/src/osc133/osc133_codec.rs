//! Module terminal_pty::osc133::osc133_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133CodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133CodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133CodecUnit {
    config: Osc133CodecConfig,
    active: bool,
}

impl Osc133CodecUnit {
    #[must_use]
    pub const fn new(config: Osc133CodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
