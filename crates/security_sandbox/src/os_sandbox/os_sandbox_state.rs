//! Module `security_sandbox::os_sandbox::os_sandbox_state`.
//!
//! Domain responsibility: active OS sandbox session registry, applied profile
//! enforcement status, violation counters, and child-process binding records.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{Result, SecuritySandboxError};
use crate::os_sandbox::os_sandbox_types::{OsSandboxBackend, OsSandboxProfile};

/// Runtime lifecycle status of a sandboxed child execution environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SandboxEnforcementPhase {
    #[default]
    Prepared,
    Active,
    ViolationDetected,
    Terminated,
}

/// Bookkeeping record for one active sandboxed sub-agent or command session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveSandboxSession {
    pub session_id: String,
    pub backend: OsSandboxBackend,
    pub phase: SandboxEnforcementPhase,
    pub process_pid: Option<u32>,
    pub denied_syscalls: u64,
    pub profile_rule_count: usize,
}

/// Stateful tracker mapping active execution sessions to validated OS sandbox profiles.
#[derive(Debug, Default)]
pub struct OsSandboxState {
    sessions: BTreeMap<String, ActiveSandboxSession>,
}

impl OsSandboxState {
    /// Creates an empty OS sandbox state tracker.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a prepared sandbox session after validating `profile`.
    pub fn register_session(
        &mut self,
        session_id: impl Into<String>,
        profile: &OsSandboxProfile,
    ) -> Result<()> {
        let id = session_id.into();
        if id.trim().is_empty() {
            return Err(SecuritySandboxError::InvalidState(
                "sandbox session_id cannot be empty".to_owned(),
            ));
        }
        profile.validate()?;
        if self.sessions.contains_key(&id) {
            return Err(SecuritySandboxError::InvalidState(format!(
                "sandbox session '{id}' already exists"
            )));
        }
        self.sessions.insert(
            id.clone(),
            ActiveSandboxSession {
                session_id: id,
                backend: profile.backend,
                phase: SandboxEnforcementPhase::Prepared,
                process_pid: None,
                denied_syscalls: 0,
                profile_rule_count: profile.path_rules.len(),
            },
        );
        Ok(())
    }

    /// Binds a live child OS PID and flips enforcement state to `Active`.
    pub fn activate_pid(&mut self, session_id: &str, pid: u32) -> Result<()> {
        let session = self.sessions.get_mut(session_id).ok_or_else(|| {
            SecuritySandboxError::NotFound(format!("sandbox session '{session_id}' not found"))
        })?;
        session.process_pid = Some(pid);
        session.phase = SandboxEnforcementPhase::Active;
        debug!(target: "security_sandbox", session = session_id, pid, "activated OS sandbox");
        Ok(())
    }

    /// Records a blocked syscall / filesystem access violation against `session_id`.
    pub fn record_violation(&mut self, session_id: &str) -> Result<u64> {
        let session = self.sessions.get_mut(session_id).ok_or_else(|| {
            SecuritySandboxError::NotFound(format!("sandbox session '{session_id}' not found"))
        })?;
        session.denied_syscalls = session.denied_syscalls.saturating_add(1);
        session.phase = SandboxEnforcementPhase::ViolationDetected;
        Ok(session.denied_syscalls)
    }

    /// Marks `session_id` terminated and returns the final session snapshot.
    pub fn close_session(&mut self, session_id: &str) -> Result<ActiveSandboxSession> {
        let mut session = self.sessions.remove(session_id).ok_or_else(|| {
            SecuritySandboxError::NotFound(format!("sandbox session '{session_id}' not found"))
        })?;
        session.phase = SandboxEnforcementPhase::Terminated;
        Ok(session)
    }

    /// Number of currently tracked non-closed sandbox sessions.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.sessions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::os_sandbox::os_sandbox_types::{
        MountAccessKind, SandboxNetworkPolicy, SandboxPathRule,
    };

    #[test]
    fn manages_os_sandbox_session_lifecycle_and_violations() -> Result<()> {
        let profile = OsSandboxProfile {
            profile_id: "coder-box".to_owned(),
            backend: OsSandboxBackend::MacOsSeatbelt,
            network: SandboxNetworkPolicy::Disabled,
            allow_fork_exec: true,
            path_rules: vec![SandboxPathRule {
                path_prefix: "/workspace".to_owned(),
                access: MountAccessKind::ReadWrite,
            }],
        };
        let mut state = OsSandboxState::new();
        state.register_session("sess-1", &profile)?;
        state.activate_pid("sess-1", 4321)?;
        assert_eq!(state.record_violation("sess-1")?, 1);

        let closed = state.close_session("sess-1")?;
        assert_eq!(closed.phase, SandboxEnforcementPhase::Terminated);
        assert_eq!(closed.denied_syscalls, 1);
        assert_eq!(state.active_count(), 0);
        Ok(())
    }
}
