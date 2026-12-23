//! Module `browser_subagent::chromium::chromium_config`.
//!
//! Domain responsibility: browser pool concurrency limits, launch profile
//! validation, temporary user-data-dir isolation, and navigation timeouts.

use serde::{Deserialize, Serialize};

use crate::chromium::chromium_types::ChromiumLaunchProfile;
use crate::error::{BrowserSubagentError, Result};

/// Runtime settings managing supervised headless Chromium worker processes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumConfig {
    pub launch_profile: ChromiumLaunchProfile,
    pub max_concurrent_tabs: usize,
    pub navigation_timeout_ms: u64,
    pub startup_timeout_ms: u64,
    pub clear_cookies_between_sessions: bool,
}

impl Default for ChromiumConfig {
    fn default() -> Self {
        Self {
            launch_profile: ChromiumLaunchProfile::default(),
            max_concurrent_tabs: 4,
            navigation_timeout_ms: 20_000,
            startup_timeout_ms: 10_000,
            clear_cookies_between_sessions: true,
        }
    }
}

impl ChromiumConfig {
    /// Validates launch profile arguments, positive tab limits, and timeouts.
    pub fn validate(&self) -> Result<()> {
        self.launch_profile.validate()?;
        if self.max_concurrent_tabs == 0
            || self.navigation_timeout_ms == 0
            || self.startup_timeout_ms == 0
        {
            return Err(BrowserSubagentError::InvalidState(
                "chromium tab limit, navigation timeout, and startup timeout must be > 0"
                    .to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_chromium_config_and_launch_profile() -> Result<()> {
        ChromiumConfig::default().validate()?;
        let zero = ChromiumConfig {
            max_concurrent_tabs: 0,
            ..ChromiumConfig::default()
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
