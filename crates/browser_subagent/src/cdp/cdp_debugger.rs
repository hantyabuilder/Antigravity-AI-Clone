//! Module browser_subagent::cdp::cdp_debugger.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpDebuggerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CdpDebuggerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CdpDebuggerUnit {
    config: CdpDebuggerConfig,
    active: bool,
}

impl CdpDebuggerUnit {
    #[must_use]
    pub const fn new(config: CdpDebuggerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
