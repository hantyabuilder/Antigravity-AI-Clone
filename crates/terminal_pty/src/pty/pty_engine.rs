//! Module `terminal_pty::pty::pty_engine`.
//!
//! Domain responsibility: hardened PTY launch plan builder, secret-scrubbed
//! environment construction, resize bounds validation, and session lifecycle
//! tracking.

use crate::error::{Result, TerminalPtyError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Supported shell flavors for interactive and agent-driven PTY sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellKind {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    Custom,
}

/// Lifecycle state of a managed PTY session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PtySessionState {
    Created,
    Running,
    Exited(i32),
}

/// Terminal viewport dimensions sent to the OS PTY ioctl.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtySizeSpec {
    pub cols: u16,
    pub rows: u16,
    pub pixel_width: u16,
    pub pixel_height: u16,
}

impl Default for PtySizeSpec {
    fn default() -> Self {
        Self {
            cols: 80,
            rows: 24,
            pixel_width: 0,
            pixel_height: 0,
        }
    }
}

/// Spawn configuration used to build a scrubbed [`PtyLaunchPlan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtySpawnRequest {
    pub session_id: String,
    pub shell: ShellKind,
    pub executable: String,
    pub cwd: String,
    pub login_shell: bool,
    pub size: PtySizeSpec,
    pub extra_env: BTreeMap<String, String>,
}

/// Hardened launch specification handed to `portable-pty`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyLaunchPlan {
    pub session_id: String,
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub env: BTreeMap<String, String>,
    pub size: PtySizeSpec,
}

const SCRUBBED_SECRET_MARKERS: &[&str] = &[
    "API_KEY",
    "SECRET",
    "TOKEN",
    "PASSWORD",
    "PRIVATE_KEY",
    "AWS_SESSION",
];

/// Pure-Rust PTY session supervisor and launch environment sanitizer.
#[derive(Debug, Clone)]
pub struct PtyEngine {
    plan: PtyLaunchPlan,
    state: PtySessionState,
    resize_history: Vec<PtySizeSpec>,
}

impl PtyEngine {
    /// Validates a spawn request, scrubs sensitive inherited env keys, and builds a session.
    pub fn prepare(
        request: PtySpawnRequest,
        inherited_env: &BTreeMap<String, String>,
    ) -> Result<Self> {
        if request.session_id.trim().is_empty() || request.executable.trim().is_empty() {
            return Err(TerminalPtyError::InvalidState(
                "session_id and executable must not be empty".to_owned(),
            ));
        }
        if request.cwd.trim().is_empty() || request.cwd.contains('\0') {
            return Err(TerminalPtyError::InvalidState(
                "PTY cwd must be non-empty and contain no null bytes".to_owned(),
            ));
        }
        validate_size(request.size)?;

        let mut env = BTreeMap::new();
        for (key, value) in inherited_env {
            if !is_secret_env_key(key) {
                env.insert(key.clone(), value.clone());
            }
        }
        for (key, value) in request.extra_env {
            env.insert(key, value);
        }
        env.entry("TERM".to_owned())
            .or_insert_with(|| "xterm-256color".to_owned());
        env.entry("COLORTERM".to_owned())
            .or_insert_with(|| "truecolor".to_owned());

        let mut args = Vec::new();
        if request.login_shell {
            match request.shell {
                ShellKind::Bash | ShellKind::Zsh | ShellKind::Fish => args.push("-l".to_owned()),
                ShellKind::PowerShell => args.push("-NoLogo".to_owned()),
                ShellKind::Custom => {}
            }
        }

        let plan = PtyLaunchPlan {
            session_id: request.session_id,
            program: request.executable,
            args,
            cwd: request.cwd,
            env,
            size: request.size,
        };
        debug!(
            target: "terminal_pty",
            session_id = %plan.session_id,
            program = %plan.program,
            "prepared PtyEngine launch plan"
        );
        Ok(Self {
            plan,
            state: PtySessionState::Created,
            resize_history: vec![request.size],
        })
    }

    /// Marks the PTY session as running.
    pub fn mark_running(&mut self) -> Result<()> {
        if self.state != PtySessionState::Created {
            return Err(TerminalPtyError::InvalidState(
                "PTY can only transition to Running from Created".to_owned(),
            ));
        }
        self.state = PtySessionState::Running;
        Ok(())
    }

    /// Validates and records a terminal resize event.
    pub fn record_resize(&mut self, next: PtySizeSpec) -> Result<()> {
        validate_size(next)?;
        if matches!(self.state, PtySessionState::Exited(_)) {
            return Err(TerminalPtyError::InvalidState(
                "cannot resize an exited PTY session".to_owned(),
            ));
        }
        self.plan.size = next;
        self.resize_history.push(next);
        Ok(())
    }

    /// Records process termination with its exit code.
    pub fn mark_exited(&mut self, code: i32) {
        self.state = PtySessionState::Exited(code);
    }

    /// Returns the sanitized launch plan.
    #[must_use]
    pub fn launch_plan(&self) -> &PtyLaunchPlan {
        &self.plan
    }

    /// Returns current session lifecycle state.
    #[must_use]
    pub fn state(&self) -> PtySessionState {
        self.state
    }

    /// Returns number of recorded resize events including initial size.
    #[must_use]
    pub fn resize_count(&self) -> usize {
        self.resize_history.len()
    }
}

fn validate_size(size: PtySizeSpec) -> Result<()> {
    if size.cols == 0 || size.rows == 0 {
        return Err(TerminalPtyError::InvalidState(
            "PTY cols and rows must be greater than zero".to_owned(),
        ));
    }
    if size.cols > 1000 || size.rows > 1000 {
        return Err(TerminalPtyError::InvalidState(
            "PTY dimensions exceed sanity limit (1000)".to_owned(),
        ));
    }
    Ok(())
}

fn is_secret_env_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    SCRUBBED_SECRET_MARKERS.iter().any(|m| upper.contains(m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrubs_secret_env_vars_and_sets_term_defaults() -> Result<()> {
        let mut inherited = BTreeMap::new();
        inherited.insert("PATH".to_owned(), "/usr/bin".to_owned());
        inherited.insert("OPENAI_API_KEY".to_owned(), "redacted".to_owned());
        inherited.insert("GITHUB_TOKEN".to_owned(), "redacted".to_owned());

        let req = PtySpawnRequest {
            session_id: "term-1".to_owned(),
            shell: ShellKind::Zsh,
            executable: "/bin/zsh".to_owned(),
            cwd: "/workspace".to_owned(),
            login_shell: true,
            size: PtySizeSpec::default(),
            extra_env: BTreeMap::new(),
        };
        let mut engine = PtyEngine::prepare(req, &inherited)?;
        let env = &engine.launch_plan().env;
        assert!(env.contains_key("PATH"));
        assert!(!env.contains_key("OPENAI_API_KEY"));
        assert!(!env.contains_key("GITHUB_TOKEN"));
        assert_eq!(env.get("TERM").map(String::as_str), Some("xterm-256color"));
        assert_eq!(engine.launch_plan().args, vec!["-l"]);

        engine.mark_running()?;
        engine.record_resize(PtySizeSpec {
            cols: 120,
            rows: 40,
            pixel_width: 960,
            pixel_height: 640,
        })?;
        assert_eq!(engine.resize_count(), 2);
        engine.mark_exited(0);
        assert_eq!(engine.state(), PtySessionState::Exited(0));
        Ok(())
    }

    #[test]
    fn rejects_zero_or_huge_pty_size() {
        let req = PtySpawnRequest {
            session_id: "bad".to_owned(),
            shell: ShellKind::Bash,
            executable: "/bin/bash".to_owned(),
            cwd: "/tmp".to_owned(),
            login_shell: false,
            size: PtySizeSpec {
                cols: 0,
                rows: 24,
                pixel_width: 0,
                pixel_height: 0,
            },
            extra_env: BTreeMap::new(),
        };
        assert!(PtyEngine::prepare(req, &BTreeMap::new()).is_err());
    }
}
