//! Module `browser_subagent::chromium::chromium_state`.
//!
//! Domain responsibility: supervised Chromium process runtime state tracking PID,
//! active CDP WebSocket port, open target tabs, and crash-restart tallies.

use serde::{Deserialize, Serialize};

use crate::chromium::chromium_config::ChromiumConfig;
use crate::chromium::chromium_engine::ChromiumState as ChromiumLifecycle;
use crate::error::{BrowserSubagentError, Result};

/// Live supervision state for an isolated Chromium sub-agent instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumRuntimeState {
    pub lifecycle: ChromiumLifecycle,
    pub process_pid: Option<u32>,
    pub cdp_port: Option<u16>,
    pub websocket_url: Option<String>,
    pub active_target_ids: Vec<String>,
    pub restart_count: u32,
}

impl ChromiumRuntimeState {
    /// Initializes an idle Chromium state validated against `config`.
    pub fn from_config(config: &ChromiumConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            lifecycle: ChromiumLifecycle::Stopped,
            process_pid: None,
            cdp_port: None,
            websocket_url: None,
            active_target_ids: Vec::new(),
            restart_count: 0,
        })
    }

    /// Transitions process into `Running` with bound OS PID and CDP WebSocket URI.
    pub fn mark_running(&mut self, pid: u32, port: u16, ws_url: impl Into<String>) -> Result<()> {
        if pid == 0 || port == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "chromium pid and cdp port must be non-zero".to_owned(),
            ));
        }
        let url = ws_url.into();
        if !url.starts_with("ws://") && !url.starts_with("wss://") {
            return Err(BrowserSubagentError::InvalidState(
                "chromium websocket_url must use ws:// or wss://".to_owned(),
            ));
        }
        self.lifecycle = ChromiumLifecycle::Running;
        self.process_pid = Some(pid);
        self.cdp_port = Some(port);
        self.websocket_url = Some(url);
        Ok(())
    }

    /// Records clean shutdown or unexpected process termination.
    pub fn mark_stopped(&mut self, crashed: bool) {
        self.lifecycle = if crashed {
            ChromiumLifecycle::Crashed
        } else {
            ChromiumLifecycle::Stopped
        };
        if crashed {
            self.restart_count = self.restart_count.saturating_add(1);
        }
        self.process_pid = None;
        self.websocket_url = None;
        self.active_target_ids.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_launch_and_crash_restart_tally() {
        let mut st = ChromiumRuntimeState::from_config(&ChromiumConfig::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.mark_running(4242, 9222, "ws://127.0.0.1:9222/devtools/browser/1").is_ok());
            assert_eq!(state.lifecycle, ChromiumLifecycle::Running);
            state.mark_stopped(true);
            assert_eq!(state.lifecycle, ChromiumLifecycle::Crashed);
            assert_eq!(state.restart_count, 1);
            assert!(state.process_pid.is_none());
        }
    }
}
