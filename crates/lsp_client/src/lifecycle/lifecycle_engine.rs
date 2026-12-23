//! LSP 3.17 language server lifecycle state machine with capped exponential crash backoff.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::error::{LspClientError, Result};

/// Explicit operational state for a managed language server subprocess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerState {
    Stopped,
    Starting,
    Initializing,
    Ready,
    ShuttingDown,
    Crashed,
    Disabled,
}

/// Restart backoff limits protecting the IDE against flapping language servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestartPolicy {
    pub max_restarts: u32,
    pub base_backoff_ms: u64,
    pub max_backoff_ms: u64,
    pub reset_window_ms: u64,
}

impl Default for RestartPolicy {
    fn default() -> Self {
        Self {
            max_restarts: 4,
            base_backoff_ms: 500,
            max_backoff_ms: 15_000,
            reset_window_ms: 120_000,
        }
    }
}

/// Audited state transition stored in the lifecycle ring buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleEvent {
    pub from: ServerState,
    pub to: ServerState,
    pub timestamp_ms: u64,
    pub detail: String,
}

/// Decision emitted after reporting a server crash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrashDecision {
    RestartAfter { delay_ms: u64, attempt: u32 },
    DisableServer { total_crashes: u32 },
}

/// Tracks LSP server lifecycle transitions, crash budgets, and restart delays.
#[derive(Debug, Clone)]
pub struct LifecycleEngine {
    server_name: String,
    state: ServerState,
    policy: RestartPolicy,
    crash_timestamps_ms: VecDeque<u64>,
    history: VecDeque<LifecycleEvent>,
    max_history: usize,
}

impl LifecycleEngine {
    /// Creates a new lifecycle controller starting in [`ServerState::Stopped`].
    pub fn new(server_name: impl Into<String>, policy: RestartPolicy) -> Result<Self> {
        let name = server_name.into();
        if name.trim().is_empty() {
            return Err(LspClientError::InvalidState(
                "LSP server name cannot be empty".to_owned(),
            ));
        }
        if policy.base_backoff_ms == 0 || policy.max_backoff_ms < policy.base_backoff_ms {
            return Err(LspClientError::InvalidState(
                "invalid restart backoff bounds".to_owned(),
            ));
        }
        Ok(Self {
            server_name: name,
            state: ServerState::Stopped,
            policy,
            crash_timestamps_ms: VecDeque::new(),
            history: VecDeque::new(),
            max_history: 64,
        })
    }

    /// Transitions from `Stopped` or `Crashed` into `Starting`.
    pub fn begin_start(&mut self, now_ms: u64) -> Result<()> {
        if !matches!(self.state, ServerState::Stopped | ServerState::Crashed) {
            return Err(LspClientError::InvalidState(format!(
                "cannot start LSP '{}' from state {:?}",
                self.server_name, self.state
            )));
        }
        self.transition(ServerState::Starting, now_ms, "spawning process");
        Ok(())
    }

    /// Transitions from `Starting` into `Initializing`.
    pub fn begin_initialize(&mut self, now_ms: u64) -> Result<()> {
        self.require_state(ServerState::Starting, "begin_initialize")?;
        self.transition(ServerState::Initializing, now_ms, "sending initialize");
        Ok(())
    }

    /// Transitions from `Initializing` into `Ready`.
    pub fn mark_ready(&mut self, now_ms: u64) -> Result<()> {
        self.require_state(ServerState::Initializing, "mark_ready")?;
        self.transition(ServerState::Ready, now_ms, "initialized");
        info!(target: "lsp_client", server = %self.server_name, "LSP server ready");
        Ok(())
    }

    /// Transitions from `Ready` or `Initializing` into `ShuttingDown`.
    pub fn begin_shutdown(&mut self, now_ms: u64) -> Result<()> {
        if !matches!(self.state, ServerState::Ready | ServerState::Initializing) {
            return Err(LspClientError::InvalidState(format!(
                "cannot shutdown LSP '{}' from state {:?}",
                self.server_name, self.state
            )));
        }
        self.transition(ServerState::ShuttingDown, now_ms, "shutdown requested");
        Ok(())
    }

    /// Transitions cleanly into `Stopped`.
    pub fn mark_stopped(&mut self, now_ms: u64) -> Result<()> {
        if !matches!(self.state, ServerState::ShuttingDown | ServerState::Starting) {
            return Err(LspClientError::InvalidState(format!(
                "cannot mark LSP '{}' stopped from state {:?}",
                self.server_name, self.state
            )));
        }
        self.transition(ServerState::Stopped, now_ms, "stopped cleanly");
        Ok(())
    }

    /// Records an unexpected crash and computes whether to restart or disable the server.
    pub fn record_crash(&mut self, now_ms: u64, reason: impl Into<String>) -> CrashDecision {
        let detail = reason.into();
        let cutoff = now_ms.saturating_sub(self.policy.reset_window_ms);
        while let Some(&oldest) = self.crash_timestamps_ms.front() {
            if oldest < cutoff {
                self.crash_timestamps_ms.pop_front();
            } else {
                break;
            }
        }
        self.crash_timestamps_ms.push_back(now_ms);
        let attempts = u32::try_from(self.crash_timestamps_ms.len()).unwrap_or(u32::MAX);

        if attempts > self.policy.max_restarts {
            self.transition(ServerState::Disabled, now_ms, detail);
            warn!(
                target: "lsp_client",
                server = %self.server_name,
                crashes = attempts,
                "disabled flapping LSP server"
            );
            return CrashDecision::DisableServer {
                total_crashes: attempts,
            };
        }

        self.transition(ServerState::Crashed, now_ms, detail);
        let shift = attempts.saturating_sub(1).min(20);
        let delay = self
            .policy
            .base_backoff_ms
            .saturating_mul(1u64 << shift)
            .min(self.policy.max_backoff_ms);
        CrashDecision::RestartAfter {
            delay_ms: delay,
            attempt: attempts,
        }
    }

    /// Returns the current lifecycle state.
    #[must_use]
    pub fn state(&self) -> ServerState {
        self.state
    }

    /// Returns recent audited lifecycle events in chronological order.
    #[must_use]
    pub fn history(&self) -> &VecDeque<LifecycleEvent> {
        &self.history
    }

    fn require_state(&self, expected: ServerState, action: &str) -> Result<()> {
        if self.state != expected {
            return Err(LspClientError::InvalidState(format!(
                "LSP '{}' cannot run {action} in state {:?} (expected {expected:?})",
                self.server_name, self.state
            )));
        }
        Ok(())
    }

    fn transition(&mut self, next: ServerState, timestamp_ms: u64, detail: impl Into<String>) {
        if self.history.len() >= self.max_history {
            self.history.pop_front();
        }
        self.history.push_back(LifecycleEvent {
            from: self.state,
            to: next,
            timestamp_ms,
            detail: detail.into(),
        });
        self.state = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backs_off_exponentially_and_disables_flapping_server() -> Result<()> {
        let mut lc = LifecycleEngine::new(
            "rust-analyzer",
            RestartPolicy {
                max_restarts: 2,
                base_backoff_ms: 500,
                max_backoff_ms: 1_500,
                reset_window_ms: 10_000,
            },
        )?;
        lc.begin_start(0)?;
        lc.begin_initialize(10)?;
        lc.mark_ready(50)?;

        assert_eq!(
            lc.record_crash(100, "EOF"),
            CrashDecision::RestartAfter {
                delay_ms: 500,
                attempt: 1
            }
        );
        lc.begin_start(600)?;
        assert_eq!(
            lc.record_crash(700, "SIGSEGV"),
            CrashDecision::RestartAfter {
                delay_ms: 1_000,
                attempt: 2
            }
        );
        assert_eq!(
            lc.record_crash(900, "SIGSEGV"),
            CrashDecision::DisableServer { total_crashes: 3 }
        );
        assert_eq!(lc.state(), ServerState::Disabled);
        Ok(())
    }
}
