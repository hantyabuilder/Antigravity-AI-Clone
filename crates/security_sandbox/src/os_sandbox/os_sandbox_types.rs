//! Module `security_sandbox::os_sandbox::os_sandbox_types`.
//!
//! Domain responsibility: OS-level process sandboxing profile types covering
//! macOS Seatbelt (`sandbox-exec`), Linux Landlock/Seccomp-BPF, and Windows Job
//! Objects with filesystem mount permissions and network egress toggles.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{Result, SecuritySandboxError};

/// Target kernel isolation backend selected at runtime for child tool processes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OsSandboxBackend {
    MacOsSeatbelt,
    LinuxLandlock,
    WindowsJobObject,
    SoftwareFallbackOnly,
}

/// Access level granted to a filesystem path rule inside the OS sandbox profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MountAccessKind {
    ReadOnly,
    ReadWrite,
    Deny,
}

/// Explicit filesystem capability rule bound into a sandbox profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxPathRule {
    pub path: PathBuf,
    pub access: MountAccessKind,
}

/// Network access policy enforced on sandboxed child processes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SandboxNetworkPolicy {
    /// Block all outbound sockets (default for build/test tool invocations).
    #[default]
    Disabled,
    /// Permit loopback TCP connections only (e.g. local dev server tests).
    LoopbackOnly,
    /// Permit full outbound network access (explicitly approved commands only).
    Unrestricted,
}

/// Complete OS-level sandbox profile constraining a spawned shell or MCP process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsSandboxProfile {
    pub profile_id: String,
    pub workspace_root: PathBuf,
    pub extra_rules: Vec<SandboxPathRule>,
    pub network: SandboxNetworkPolicy,
    pub max_memory_mb: u64,
    pub max_cpu_secs: u64,
    pub deny_fork_bomb_pids: u32,
}

impl OsSandboxProfile {
    /// Builds a restrictive default sandbox anchored to `workspace_root`.
    #[must_use]
    pub fn workspace_locked(workspace_root: impl Into<PathBuf>) -> Self {
        let root = workspace_root.into();
        Self {
            profile_id: "antigravity-workspace-default".to_owned(),
            workspace_root: root.clone(),
            extra_rules: vec![SandboxPathRule {
                path: root,
                access: MountAccessKind::ReadWrite,
            }],
            network: SandboxNetworkPolicy::Disabled,
            max_memory_mb: 4_096,
            max_cpu_secs: 300,
            deny_fork_bomb_pids: 64,
        }
    }

    /// Validates profile resource limits and verifies all mount paths are non-empty.
    pub fn validate(&self) -> Result<()> {
        if self.profile_id.trim().is_empty() || self.workspace_root.as_os_str().is_empty() {
            return Err(SecuritySandboxError::InvalidState(
                "OS sandbox profile requires non-empty profile_id and workspace_root".to_owned(),
            ));
        }
        if self.max_memory_mb < 64 || self.max_cpu_secs == 0 || self.deny_fork_bomb_pids < 2 {
            return Err(SecuritySandboxError::InvalidState(
                "OS sandbox resource limits are too low or zero".to_owned(),
            ));
        }
        for rule in &self.extra_rules {
            if rule.path.as_os_str().is_empty() {
                return Err(SecuritySandboxError::InvalidState(
                    "sandbox path rule cannot have an empty path".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Renders a macOS Seatbelt `(version 1)` SBPL policy string for this profile.
    #[must_use]
    pub fn render_seatbelt_sbpl(&self) -> String {
        let mut out = String::from("(version 1)\n(deny default)\n(allow process-exec)\n(allow process-fork)\n");
        match self.network {
            SandboxNetworkPolicy::Disabled => {}
            SandboxNetworkPolicy::LoopbackOnly => {
                out.push_str("(allow network* (local ip \"localhost:*\"))\n");
            }
            SandboxNetworkPolicy::Unrestricted => {
                out.push_str("(allow network*)\n");
            }
        }
        for rule in &self.extra_rules {
            let p = rule.path.display();
            match rule.access {
                MountAccessKind::ReadOnly => {
                    out.push_str(&format!("(allow file-read* (subpath \"{p}\"))\n"));
                }
                MountAccessKind::ReadWrite => {
                    out.push_str(&format!("(allow file-read* file-write* (subpath \"{p}\"))\n"));
                }
                MountAccessKind::Deny => {
                    out.push_str(&format!("(deny file-read* file-write* (subpath \"{p}\"))\n"));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_profile_and_renders_seatbelt_sbpl() -> Result<()> {
        let profile = OsSandboxProfile::workspace_locked("/workspace/repo");
        profile.validate()?;
        let sbpl = profile.render_seatbelt_sbpl();
        assert!(sbpl.contains("(deny default)"));
        assert!(sbpl.contains("/workspace/repo"));
        assert!(!sbpl.contains("(allow network*)"));
        Ok(())
    }
}
