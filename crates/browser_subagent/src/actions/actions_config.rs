//! Module `browser_subagent::actions::actions_config`.
//!
//! Domain responsibility: browser synthetic interaction settle waits, click-delay
//! pacing, step retry budgets, and navigation URL allowlist enforcement.

use serde::{Deserialize, Serialize};

use crate::actions::actions_types::ActionSettleMode;
use crate::error::{BrowserSubagentError, Result};

/// Runtime settings controlling synthetic click/type dispatch and settle pauses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserActionsConfig {
    pub default_settle: ActionSettleMode,
    pub settle_timeout_ms: u64,
    pub typing_key_delay_ms: u64,
    pub max_steps_per_batch: usize,
    pub capture_failure_screenshot: bool,
    pub allowed_origins: Vec<String>,
}

impl Default for BrowserActionsConfig {
    fn default() -> Self {
        Self {
            default_settle: ActionSettleMode::DomSettled,
            settle_timeout_ms: 5_000,
            typing_key_delay_ms: 12,
            max_steps_per_batch: 32,
            capture_failure_screenshot: true,
            allowed_origins: vec!["http://localhost".to_owned(), "http://127.0.0.1".to_owned()],
        }
    }
}

impl BrowserActionsConfig {
    /// Validates non-zero settle timeouts and action batch size limits.
    pub fn validate(&self) -> Result<()> {
        if self.settle_timeout_ms == 0 || self.max_steps_per_batch == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "browser actions settle_timeout_ms and max_steps_per_batch must be > 0"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` when `url` matches an allowed origin prefix (or all when unrestricted).
    #[must_use]
    pub fn is_url_allowed(&self, url: &str) -> bool {
        if self.allowed_origins.is_empty() {
            return true;
        }
        let lower = url.trim().to_ascii_lowercase();
        self.allowed_origins
            .iter()
            .any(|prefix| lower.starts_with(&prefix.to_ascii_lowercase()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_actions_config_and_origin_allowlist() -> Result<()> {
        let cfg = BrowserActionsConfig::default();
        cfg.validate()?;
        assert!(cfg.is_url_allowed("http://localhost:3000/dashboard"));
        assert!(!cfg.is_url_allowed("https://untrusted.example.com"));

        let zero = BrowserActionsConfig {
            max_steps_per_batch: 0,
            ..cfg
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
