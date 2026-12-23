//! Module `terminal_pty::shell_integration::shell_integration_types`.
//!
//! Domain responsibility: shell startup hook injection specs, environment marker
//! variables, OSC 7 CWD notifications, and shell-readiness handshake states.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};
use crate::osc133::osc133_types::ShellDialect;

/// Mechanism used to inject OSC 133 / OSC 7 scripts into an interactive child shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookInjectionMode {
    #[default]
    EnvPreload,
    TempRcFile,
    Disabled,
}

/// Configuration controlling shell prompt/command boundary integration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellIntegrationConfig {
    pub dialect: ShellDialect,
    pub mode: HookInjectionMode,
    pub emit_osc7_cwd: bool,
    pub emit_osc133_markers: bool,
    pub custom_init_script: Option<String>,
}

impl Default for ShellIntegrationConfig {
    fn default() -> Self {
        Self {
            dialect: ShellDialect::Bash,
            mode: HookInjectionMode::EnvPreload,
            emit_osc7_cwd: true,
            emit_osc133_markers: true,
            custom_init_script: None,
        }
    }
}

/// Environment variables exported to the child PTY process to enable hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellHookEnv {
    pub antigravity_shell_integration: bool,
    pub term_program: String,
    pub zdotdir_override: Option<String>,
}

impl ShellHookEnv {
    /// Converts hook settings into `(KEY, VALUE)` environment pairs for PTY spawning.
    #[must_use]
    pub fn to_env_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = vec![
            (
                "ANTIGRAVITY_SHELL_INTEGRATION".to_owned(),
                if self.antigravity_shell_integration {
                    "1".to_owned()
                } else {
                    "0".to_owned()
                },
            ),
            ("TERM_PROGRAM".to_owned(), self.term_program.clone()),
        ];
        if let Some(zdot) = &self.zdotdir_override {
            pairs.push(("ZDOTDIR".to_owned(), zdot.clone()));
        }
        pairs
    }
}

/// Parsed OSC 7 current-working-directory notification (`file://host/path`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc7CwdReport {
    pub host: Option<String>,
    pub path: String,
}

impl Osc7CwdReport {
    /// Parses a `file://[host]/path` URI payload emitted by OSC 7 sequences.
    pub fn parse_uri(uri: &str) -> Result<Self> {
        let rest = uri.trim().strip_prefix("file://").ok_or_else(|| {
            TerminalPtyError::Protocol(format!("OSC 7 URI must start with file://, got '{uri}'"))
        })?;
        let slash = rest.find('/').ok_or_else(|| {
            TerminalPtyError::Protocol(format!("OSC 7 URI missing path separator: '{uri}'"))
        })?;
        let host_part = &rest[..slash];
        let path_part = &rest[slash..];
        Ok(Self {
            host: if host_part.is_empty() {
                None
            } else {
                Some(host_part.to_owned())
            },
            path: path_part.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_osc7_uri_and_builds_pty_env_pairs() -> Result<()> {
        let report = Osc7CwdReport::parse_uri("file://devbox/home/user/repo")?;
        assert_eq!(report.host.as_deref(), Some("devbox"));
        assert_eq!(report.path, "/home/user/repo");

        let local = Osc7CwdReport::parse_uri("file:///tmp/work")?;
        assert!(local.host.is_none());
        assert_eq!(local.path, "/tmp/work");
        assert!(Osc7CwdReport::parse_uri("http://example.com/a").is_err());

        let env = ShellHookEnv {
            antigravity_shell_integration: true,
            term_program: "Antigravity".to_owned(),
            zdotdir_override: Some("/tmp/zdot".to_owned()),
        };
        let pairs = env.to_env_pairs();
        assert_eq!(pairs.len(), 3);
        Ok(())
    }
}
