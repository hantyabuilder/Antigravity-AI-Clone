//! Module `security_sandbox::os_sandbox::os_sandbox_config`.
//!
//! Domain responsibility: cross-platform OS sandbox policy presets, mount safety
//! checks, secret env-allowlist guards, and resource ceiling validation.

use crate::error::{Result, SecuritySandboxError};
use crate::os_sandbox::os_sandbox_engine::{NetworkPolicy, ResourceLimits, SandboxProfile};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tracing::debug;

/// Host isolation mechanism targeted by compiled sandbox wrappers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SandboxBackendKind {
    AutoDetect,
    LinuxBubblewrap,
    MacOsSeatbelt,
    WindowsJobObject,
}

/// Minimal sensitive OS paths never permitted in writable or read-only mounts.
const FORBIDDEN_SYSTEM_PATHS: &[&str] = &[
    "/etc/shadow",
    "/etc/sudoers",
    "/root/.ssh",
    "/var/run/docker.sock",
];

/// Declarative wrapper configuration for [`crate::os_sandbox::os_sandbox_engine::OsSandboxEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsSandboxConfig {
    pub backend: SandboxBackendKind,
    pub profile: SandboxProfile,
    pub forbid_secret_env_passthrough: bool,
    pub kill_process_group_on_timeout: bool,
}

impl OsSandboxConfig {
    /// Preset tailored for isolated Cargo compilation/testing inside `workspace_root`.
    #[must_use]
    pub fn for_cargo_workspace(workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            backend: SandboxBackendKind::AutoDetect,
            profile: SandboxProfile {
                workspace_root: workspace_root.into(),
                read_only_mounts: vec![PathBuf::from("/usr"), PathBuf::from("/lib")],
                writable_mounts: Vec::new(),
                env_allowlist: vec![
                    "PATH".to_owned(),
                    "HOME".to_owned(),
                    "CARGO_HOME".to_owned(),
                    "RUSTUP_HOME".to_owned(),
                    "TERM".to_owned(),
                ],
                network: NetworkPolicy::DenyAll,
                limits: ResourceLimits {
                    max_memory_mb: 4_096,
                    max_cpu_seconds: 180,
                    max_open_files: 1_024,
                    max_processes: 128,
                },
            },
            forbid_secret_env_passthrough: true,
            kill_process_group_on_timeout: true,
        }
    }

    /// Locked-down preset for read-only codebase inspection commands.
    #[must_use]
    pub fn for_readonly_inspector(workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            backend: SandboxBackendKind::AutoDetect,
            profile: SandboxProfile {
                workspace_root: workspace_root.into(),
                read_only_mounts: vec![PathBuf::from("/usr")],
                writable_mounts: Vec::new(),
                env_allowlist: vec!["PATH".to_owned(), "LC_ALL".to_owned()],
                network: NetworkPolicy::DenyAll,
                limits: ResourceLimits {
                    max_memory_mb: 1_024,
                    max_cpu_seconds: 30,
                    max_open_files: 256,
                    max_processes: 16,
                },
            },
            forbid_secret_env_passthrough: true,
            kill_process_group_on_timeout: true,
        }
    }

    /// Validates mount safety, env allowlist hygiene, and non-zero resource ceilings.
    pub fn validate(&self) -> Result<()> {
        if !self.profile.workspace_root.is_absolute() {
            return Err(SecuritySandboxError::InvalidState(
                "sandbox workspace_root must be absolute".to_owned(),
            ));
        }

        let all_mounts = std::iter::once(&self.profile.workspace_root)
            .chain(self.profile.read_only_mounts.iter())
            .chain(self.profile.writable_mounts.iter());

        for mount in all_mounts {
            validate_mount_path(mount)?;
        }

        if self.profile.limits.max_memory_mb == 0
            || self.profile.limits.max_cpu_seconds == 0
            || self.profile.limits.max_open_files == 0
            || self.profile.limits.max_processes == 0
        {
            return Err(SecuritySandboxError::InvalidState(
                "all sandbox resource limits must be > 0".to_owned(),
            ));
        }

        if self.forbid_secret_env_passthrough {
            for var in &self.profile.env_allowlist {
                if looks_like_secret_env_name(var) {
                    return Err(SecuritySandboxError::InvalidState(format!(
                        "env_allowlist cannot expose sensitive variable '{var}'"
                    )));
                }
            }
        }

        debug!(
            target: "security_sandbox",
            backend = ?self.backend,
            root = %self.profile.workspace_root.display(),
            "validated OsSandboxConfig"
        );
        Ok(())
    }
}

fn validate_mount_path(path: &Path) -> Result<()> {
    if !path.is_absolute() {
        return Err(SecuritySandboxError::InvalidState(format!(
            "sandbox mount '{}' must be absolute",
            path.display()
        )));
    }
    let rendered = path.to_string_lossy();
    if rendered.contains('\0') {
        return Err(SecuritySandboxError::Protocol(
            "sandbox mount contains null byte".to_owned(),
        ));
    }
    if FORBIDDEN_SYSTEM_PATHS.iter().any(|bad| rendered == *bad) {
        return Err(SecuritySandboxError::InvalidState(format!(
            "mount '{}' is forbidden by sandbox security policy",
            rendered
        )));
    }
    Ok(())
}

fn looks_like_secret_env_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper.contains("KEY")
        || upper.contains("TOKEN")
        || upper.contains("SECRET")
        || upper.contains("PASSWORD")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_cargo_preset_and_blocks_secret_env_or_sensitive_mounts() -> Result<()> {
        let cfg = OsSandboxConfig::for_cargo_workspace("/tmp/antigravity_ws");
        cfg.validate()?;

        let mut bad_env = cfg.clone();
        bad_env.profile.env_allowlist.push("OPENAI_API_KEY".to_owned());
        assert!(bad_env.validate().is_err());

        let mut bad_mount = cfg;
        bad_mount
            .profile
            .writable_mounts
            .push(PathBuf::from("/var/run/docker.sock"));
        assert!(bad_mount.validate().is_err());
        Ok(())
    }

    #[test]
    fn rejects_relative_workspace_root() {
        let cfg = OsSandboxConfig::for_readonly_inspector("relative/path");
        assert!(cfg.validate().is_err());
    }
}
