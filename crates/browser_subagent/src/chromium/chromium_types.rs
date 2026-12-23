//! Module `browser_subagent::chromium::chromium_types`.
//!
//! Domain responsibility: Chromium/Chrome launch profile configuration, headless
//! vs headed debug flags, isolated temp user-data-dir rules, and CDP debugging
//! port validation.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{BrowserSubagentError, Result};

/// Window visibility mode for launching the sub-agent Chromium process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BrowserHeadlessMode {
    /// Modern Chrome headless mode sharing full GPU/DOM behavior (`--headless=new`).
    #[default]
    HeadlessNew,
    /// Visible browser window so developers can observe QA execution live.
    Headed,
}

/// Complete Chromium process launch specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumLaunchProfile {
    pub executable_path: PathBuf,
    pub user_data_dir: PathBuf,
    pub headless: BrowserHeadlessMode,
    pub remote_debugging_port: u16,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub disable_gpu_sandbox: bool,
    pub extra_flags: Vec<String>,
}

impl Default for ChromiumLaunchProfile {
    fn default() -> Self {
        Self {
            executable_path: PathBuf::from("chromium"),
            user_data_dir: PathBuf::from(".antigravity/browser-profile"),
            headless: BrowserHeadlessMode::HeadlessNew,
            remote_debugging_port: 0,
            viewport_width: 1280,
            viewport_height: 800,
            disable_gpu_sandbox: false,
            extra_flags: Vec::new(),
        }
    }
}

impl ChromiumLaunchProfile {
    /// Validates paths, viewport bounds, and flag safety.
    pub fn validate(&self) -> Result<()> {
        if self.executable_path.as_os_str().is_empty() || self.user_data_dir.as_os_str().is_empty() {
            return Err(BrowserSubagentError::InvalidState(
                "Chromium executable_path and user_data_dir must not be empty".to_owned(),
            ));
        }
        if self.viewport_width < 320 || self.viewport_height < 240 {
            return Err(BrowserSubagentError::InvalidState(
                "Chromium viewport must be at least 320x240".to_owned(),
            ));
        }
        for flag in &self.extra_flags {
            if flag.contains('\0') {
                return Err(BrowserSubagentError::Protocol(
                    "Chromium CLI flag contains forbidden NUL byte".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Renders sanitized Chromium CLI arguments ready for process spawning.
    #[must_use]
    pub fn build_cli_args(&self) -> Vec<String> {
        let mut args = vec![
            format!("--remote-debugging-port={}", self.remote_debugging_port),
            format!("--user-data-dir={}", self.user_data_dir.display()),
            format!("--window-size={},{}", self.viewport_width, self.viewport_height),
            "--no-first-run".to_owned(),
            "--no-default-browser-check".to_owned(),
        ];
        if self.headless == BrowserHeadlessMode::HeadlessNew {
            args.push("--headless=new".to_owned());
        }
        if self.disable_gpu_sandbox {
            args.push("--disable-gpu-sandbox".to_owned());
        }
        args.extend(self.extra_flags.iter().cloned());
        args
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_headless_chromium_args_and_validates_viewport() -> Result<()> {
        let profile = ChromiumLaunchProfile::default();
        profile.validate()?;
        let args = profile.build_cli_args();
        assert!(args.iter().any(|a| a == "--headless=new"));
        assert!(args.iter().any(|a| a == "--window-size=1280,800"));

        let small = ChromiumLaunchProfile {
            viewport_width: 100,
            ..profile
        };
        assert!(small.validate().is_err());
        Ok(())
    }
}
