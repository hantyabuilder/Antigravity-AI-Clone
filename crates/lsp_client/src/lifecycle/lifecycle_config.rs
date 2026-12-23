//! Module `lsp_client::lifecycle::lifecycle_config`.
//!
//! Domain responsibility: workspace LSP supervisor restart backoff, stderr
//! trace capture caps, and lifecycle configuration wrapper presets.

use serde::{Deserialize, Serialize};

use crate::error::{LspClientError, Result};
use crate::lifecycle::lifecycle_types::ServerLifecycleConfig;

/// Runtime supervisor settings wrapping [`ServerLifecycleConfig`] with crash-loop guards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspLifecycleRuntimeConfig {
    pub lifecycle: ServerLifecycleConfig,
    pub restart_backoff_ms: u64,
    pub stable_uptime_reset_ms: u64,
    pub max_stderr_lines_retained: usize,
    pub auto_sync_open_buffers_on_restart: bool,
}

impl Default for LspLifecycleRuntimeConfig {
    fn default() -> Self {
        Self {
            lifecycle: ServerLifecycleConfig::default(),
            restart_backoff_ms: 750,
            stable_uptime_reset_ms: 30_000,
            max_stderr_lines_retained: 500,
            auto_sync_open_buffers_on_restart: true,
        }
    }
}

impl LspLifecycleRuntimeConfig {
    /// Validates nested lifecycle settings and non-zero crash-recovery timers.
    pub fn validate(&self) -> Result<()> {
        self.lifecycle.validate()?;
        if self.restart_backoff_ms == 0
            || self.stable_uptime_reset_ms == 0
            || self.max_stderr_lines_retained == 0
        {
            return Err(LspClientError::InvalidState(
                "LSP lifecycle backoff, uptime reset, and stderr cap must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_lsp_lifecycle_runtime_config() -> Result<()> {
        LspLifecycleRuntimeConfig::default().validate()?;
        let zero = LspLifecycleRuntimeConfig {
            restart_backoff_ms: 0,
            ..LspLifecycleRuntimeConfig::default()
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
