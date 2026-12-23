//! Module `security_sandbox::os_sandbox::os_sandbox_builder`.
//!
//! Domain responsibility: fluent validated construction of [`OsSandboxProfile`]
//! objects anchored to the workspace root with explicit path mount rules,
//! network egress gates, and resource ceilings.

use std::path::PathBuf;

use crate::error::{Result, SecuritySandboxError};
use crate::os_sandbox::os_sandbox_types::{
    MountAccessKind, OsSandboxProfile, SandboxNetworkPolicy, SandboxPathRule,
};

/// Fluent builder for constructing validated [`OsSandboxProfile`] policies.
#[derive(Debug, Clone)]
pub struct OsSandboxBuilder {
    profile_id: String,
    workspace_root: PathBuf,
    extra_rules: Vec<SandboxPathRule>,
    network: SandboxNetworkPolicy,
    max_memory_mb: u64,
    max_cpu_secs: u64,
    deny_fork_bomb_pids: u32,
}

impl OsSandboxBuilder {
    /// Initializes a workspace-locked sandbox builder rooted at `workspace_root`.
    #[must_use]
    pub fn workspace_locked(profile_id: impl Into<String>, workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            profile_id: profile_id.into(),
            workspace_root: workspace_root.into(),
            extra_rules: Vec::new(),
            network: SandboxNetworkPolicy::Disabled,
            max_memory_mb: 2048,
            max_cpu_secs: 120,
            deny_fork_bomb_pids: 64,
        }
    }

    /// Grants explicit read-only access to `path` (e.g., `/usr/lib` or Cargo registry).
    #[must_use]
    pub fn allow_read_only(mut self, path: impl Into<PathBuf>) -> Self {
        self.extra_rules.push(SandboxPathRule {
            path: path.into(),
            access: MountAccessKind::ReadOnly,
        });
        self
    }

    /// Grants explicit read-write access to `path` (e.g., target build cache directory).
    #[must_use]
    pub fn allow_read_write(mut self, path: impl Into<PathBuf>) -> Self {
        self.extra_rules.push(SandboxPathRule {
            path: path.into(),
            access: MountAccessKind::ReadWrite,
        });
        self
    }

    /// Explicitly denies access to a sensitive sub-path (`~/.ssh`, `.env`, etc.).
    #[must_use]
    pub fn deny_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.extra_rules.push(SandboxPathRule {
            path: path.into(),
            access: MountAccessKind::Deny,
        });
        self
    }

    /// Sets network egress policy for sandboxed child execution.
    #[must_use]
    pub const fn network(mut self, policy: SandboxNetworkPolicy) -> Self {
        self.network = policy;
        self
    }

    /// Configures memory cap in MiB and CPU seconds ceiling.
    #[must_use]
    pub const fn limits(mut self, max_memory_mb: u64, max_cpu_secs: u64, max_pids: u32) -> Self {
        self.max_memory_mb = max_memory_mb;
        self.max_cpu_secs = max_cpu_secs;
        self.deny_fork_bomb_pids = max_pids;
        self
    }

    /// Validates all profile fields and emits an [`OsSandboxProfile`].
    pub fn build(self) -> Result<OsSandboxProfile> {
        if self.profile_id.trim().is_empty() {
            return Err(SecuritySandboxError::InvalidPolicy(
                "sandbox profile_id must not be empty".to_owned(),
            ));
        }
        if !self.workspace_root.is_absolute() {
            return Err(SecuritySandboxError::InvalidPolicy(
                "sandbox workspace_root must be an absolute path".to_owned(),
            ));
        }
        if self.max_memory_mb == 0 || self.max_cpu_secs == 0 || self.deny_fork_bomb_pids == 0 {
            return Err(SecuritySandboxError::InvalidPolicy(
                "sandbox memory, cpu, and pid limits must be >= 1".to_owned(),
            ));
        }

        let mut rules = vec![SandboxPathRule {
            path: self.workspace_root.clone(),
            access: MountAccessKind::ReadWrite,
        }];
        rules.extend(self.extra_rules);

        Ok(OsSandboxProfile {
            profile_id: self.profile_id,
            workspace_root: self.workspace_root,
            extra_rules: rules,
            network: self.network,
            max_memory_mb: self.max_memory_mb,
            max_cpu_secs: self.max_cpu_secs,
            deny_fork_bomb_pids: self.deny_fork_bomb_pids,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_workspace_locked_profile_and_rejects_relative_root() {
        let bad = OsSandboxBuilder::workspace_locked("p1", "relative/dir").build();
        assert!(bad.is_err());

        let good = OsSandboxBuilder::workspace_locked("cargo-test", "/workspace/antigravity")
            .allow_read_only("/usr/local/rustup")
            .deny_path("/workspace/antigravity/.env")
            .network(SandboxNetworkPolicy::LoopbackOnly)
            .limits(4096, 180, 128)
            .build();
        assert!(good.is_ok());
        if let Ok(profile) = good {
            assert_eq!(profile.extra_rules.len(), 3);
            assert_eq!(profile.network, SandboxNetworkPolicy::LoopbackOnly);
        }
    }
}
