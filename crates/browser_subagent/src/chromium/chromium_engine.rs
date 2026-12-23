//! Module `browser_subagent::chromium::chromium_engine`.
//!
//! Domain responsibility: headless Chromium launch argument builder,
//! DevToolsActivePort endpoint validator (loopback-only by default), and
//! crash-backoff lifecycle supervisor.

use crate::error::{BrowserSubagentError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Lifecycle state of the managed headless Chromium process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChromiumState {
    Stopped,
    Starting,
    Ready,
    Draining,
}

/// Configuration for launching a headless Chromium instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumLaunchConfig {
    pub binary_path: String,
    pub user_data_dir: String,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub headless_new: bool,
    pub disable_gpu: bool,
    pub allow_no_sandbox: bool,
    pub proxy_server: Option<String>,
    pub allow_remote_cdp: bool,
    pub max_restarts: u32,
    pub base_backoff_ms: u64,
}

impl Default for ChromiumLaunchConfig {
    fn default() -> Self {
        Self {
            binary_path: "chromium".to_owned(),
            user_data_dir: "/tmp/antigravity-chromium-profile".to_owned(),
            viewport_width: 1280,
            viewport_height: 800,
            headless_new: true,
            disable_gpu: true,
            allow_no_sandbox: false,
            proxy_server: None,
            allow_remote_cdp: false,
            max_restarts: 5,
            base_backoff_ms: 500,
        }
    }
}

/// Validated CDP browser debugging endpoint extracted from `DevToolsActivePort`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevToolsEndpoint {
    pub port: u16,
    pub browser_path: String,
    pub ws_url: String,
}

/// Pure-Rust supervisor modeling Chromium launch flags and restart policy.
#[derive(Debug, Clone)]
pub struct ChromiumEngine {
    config: ChromiumLaunchConfig,
    state: ChromiumState,
    restart_count: u32,
    active_endpoint: Option<DevToolsEndpoint>,
}

impl ChromiumEngine {
    /// Validates configuration and initializes the supervisor in `Stopped` state.
    pub fn new(config: ChromiumLaunchConfig) -> Result<Self> {
        if config.binary_path.trim().is_empty() || config.user_data_dir.trim().is_empty() {
            return Err(BrowserSubagentError::InvalidState(
                "binary_path and user_data_dir must not be empty".to_owned(),
            ));
        }
        if config.viewport_width == 0 || config.viewport_height == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "viewport dimensions must be greater than zero".to_owned(),
            ));
        }
        if config.base_backoff_ms == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "base_backoff_ms must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "browser_subagent",
            binary = %config.binary_path,
            "initialized ChromiumEngine"
        );
        Ok(Self {
            config,
            state: ChromiumState::Stopped,
            restart_count: 0,
            active_endpoint: None,
        })
    }

    /// Generates hardened Chromium command-line flags using an ephemeral debug port.
    #[must_use]
    pub fn build_launch_args(&self) -> Vec<String> {
        let mut args = vec![
            "--remote-debugging-port=0".to_owned(),
            "--remote-debugging-address=127.0.0.1".to_owned(),
            format!("--user-data-dir={}", self.config.user_data_dir),
            format!(
                "--window-size={},{}",
                self.config.viewport_width, self.config.viewport_height
            ),
            "--disable-dev-shm-usage".to_owned(),
            "--no-first-run".to_owned(),
            "--no-default-browser-check".to_owned(),
            "--disable-background-networking".to_owned(),
            "--disable-sync".to_owned(),
            "--mute-audio".to_owned(),
        ];
        if self.config.headless_new {
            args.push("--headless=new".to_owned());
        } else {
            args.push("--headless".to_owned());
        }
        if self.config.disable_gpu {
            args.push("--disable-gpu".to_owned());
        }
        if self.config.allow_no_sandbox {
            args.push("--no-sandbox".to_owned());
        }
        if let Some(proxy) = &self.config.proxy_server {
            if !proxy.trim().is_empty() {
                args.push(format!("--proxy-server={}", proxy.trim()));
            }
        }
        args
    }

    /// Parses and validates a `DevToolsActivePort` file payload.
    pub fn parse_devtools_active_port(&self, content: &str) -> Result<DevToolsEndpoint> {
        let mut lines = content.lines().map(str::trim).filter(|l| !l.is_empty());
        let port_str = lines.next().ok_or_else(|| {
            BrowserSubagentError::Protocol("DevToolsActivePort missing port line".to_owned())
        })?;
        let path_str = lines.next().ok_or_else(|| {
            BrowserSubagentError::Protocol("DevToolsActivePort missing browser path".to_owned())
        })?;
        let port: u16 = port_str.parse().map_err(|_| {
            BrowserSubagentError::Protocol(format!("invalid CDP port '{port_str}'"))
        })?;
        if port == 0 {
            return Err(BrowserSubagentError::Protocol(
                "CDP port must be non-zero".to_owned(),
            ));
        }
        if !path_str.starts_with("/devtools/browser/") {
            return Err(BrowserSubagentError::Protocol(format!(
                "unexpected CDP browser path '{path_str}'"
            )));
        }
        let ws_url = format!("ws://127.0.0.1:{port}{path_str}");
        self.validate_ws_url(&ws_url)?;
        Ok(DevToolsEndpoint {
            port,
            browser_path: path_str.to_owned(),
            ws_url,
        })
    }

    /// Validates that a CDP WebSocket URL obeys loopback-only security defaults.
    pub fn validate_ws_url(&self, ws_url: &str) -> Result<()> {
        let stripped = ws_url
            .strip_prefix("ws://")
            .or_else(|| ws_url.strip_prefix("wss://"))
            .ok_or_else(|| {
                BrowserSubagentError::Protocol("CDP endpoint must use ws:// or wss://".to_owned())
            })?;
        let host_port = stripped.split('/').next().unwrap_or("");
        let host = if host_port.starts_with('[') {
            host_port.split(']').next().unwrap_or("").trim_start_matches('[')
        } else {
            host_port.split(':').next().unwrap_or("")
        };
        let is_loopback = host == "127.0.0.1" || host == "localhost" || host == "::1";
        if !self.config.allow_remote_cdp && !is_loopback {
            return Err(BrowserSubagentError::InvalidState(format!(
                "refusing non-loopback CDP host '{host}'"
            )));
        }
        Ok(())
    }

    /// Transitions lifecycle state to `Starting`.
    pub fn mark_starting(&mut self) -> Result<()> {
        if self.state != ChromiumState::Stopped {
            return Err(BrowserSubagentError::InvalidState(
                "can only start Chromium from Stopped state".to_owned(),
            ));
        }
        self.state = ChromiumState::Starting;
        self.active_endpoint = None;
        Ok(())
    }

    /// Marks Chromium `Ready` once its CDP endpoint has been verified.
    pub fn mark_ready(&mut self, endpoint: DevToolsEndpoint) -> Result<()> {
        if self.state != ChromiumState::Starting {
            return Err(BrowserSubagentError::InvalidState(
                "can only become Ready from Starting state".to_owned(),
            ));
        }
        self.validate_ws_url(&endpoint.ws_url)?;
        self.state = ChromiumState::Ready;
        self.restart_count = 0;
        self.active_endpoint = Some(endpoint);
        Ok(())
    }

    /// Transitions to `Draining` during graceful shutdown.
    pub fn mark_draining(&mut self) {
        self.state = ChromiumState::Draining;
    }

    /// Records a clean stop and clears active endpoint metadata.
    pub fn mark_stopped(&mut self) {
        self.state = ChromiumState::Stopped;
        self.active_endpoint = None;
    }

    /// Records an unexpected exit and returns the backoff delay in ms if restart is allowed.
    pub fn record_crash(&mut self) -> Option<u64> {
        self.state = ChromiumState::Stopped;
        self.active_endpoint = None;
        if self.restart_count >= self.config.max_restarts {
            return None;
        }
        let exp = self.restart_count.min(6);
        let multiplier = 1u64.checked_shl(exp).unwrap_or(64);
        self.restart_count = self.restart_count.saturating_add(1);
        Some(self.config.base_backoff_ms.saturating_mul(multiplier))
    }

    /// Current lifecycle state.
    #[must_use]
    pub fn state(&self) -> ChromiumState {
        self.state
    }

    /// Active verified CDP endpoint when ready.
    #[must_use]
    pub fn active_endpoint(&self) -> Option<&DevToolsEndpoint> {
        self.active_endpoint.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_hardened_flags_and_parses_active_port() -> Result<()> {
        let engine = ChromiumEngine::new(ChromiumLaunchConfig::default())?;
        let args = engine.build_launch_args();
        assert!(args.iter().any(|a| a == "--headless=new"));
        assert!(args.iter().any(|a| a == "--remote-debugging-address=127.0.0.1"));
        assert!(!args.iter().any(|a| a == "--no-sandbox"));

        let ep = engine.parse_devtools_active_port("9222\n/devtools/browser/abc-123\n")?;
        assert_eq!(ep.port, 9222);
        assert_eq!(ep.ws_url, "ws://127.0.0.1:9222/devtools/browser/abc-123");
        Ok(())
    }

    #[test]
    fn rejects_remote_cdp_and_caps_crash_backoff() -> Result<()> {
        let mut engine = ChromiumEngine::new(ChromiumLaunchConfig {
            max_restarts: 2,
            base_backoff_ms: 100,
            ..ChromiumLaunchConfig::default()
        })?;
        assert!(engine.validate_ws_url("ws://evil.example:9222/devtools/browser/x").is_err());

        engine.mark_starting()?;
        assert_eq!(engine.record_crash(), Some(100));
        assert_eq!(engine.record_crash(), Some(200));
        assert_eq!(engine.record_crash(), None);
        Ok(())
    }
}
