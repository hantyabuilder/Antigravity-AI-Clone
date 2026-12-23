//! OS-level process sandbox policy compiler enforcing filesystem, network, env, and resource bounds.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{Result, SecuritySandboxError};

/// Outbound networking restriction applied to sandboxed child processes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NetworkPolicy {
    DenyAll,
    LoopbackOnly,
    AllowHosts(Vec<String>),
}

/// Resource ceilings applied to prevent runaway subprocess memory or fork bombs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceLimits {
    pub max_memory_mb: u64,
    pub max_cpu_seconds: u64,
    pub max_open_files: u64,
    pub max_processes: u64,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_memory_mb: 2_048,
            max_cpu_seconds: 120,
            max_open_files: 512,
            max_processes: 64,
        }
    }
}

/// Declarative sandbox configuration wrapping agent terminal or tool subprocesses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxProfile {
    pub workspace_root: PathBuf,
    pub read_only_mounts: Vec<PathBuf>,
    pub writable_mounts: Vec<PathBuf>,
    pub env_allowlist: Vec<String>,
    pub network: NetworkPolicy,
    pub limits: ResourceLimits,
}

/// Hardened launch plan emitted by [`OsSandboxEngine::compile_command`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SandboxedCommandSpec {
    pub wrapper_program: String,
    pub wrapper_args: Vec<String>,
    pub target_program: String,
    pub target_args: Vec<String>,
    pub filtered_env: BTreeMap<String, String>,
    pub limits: ResourceLimits,
}

/// Compiles strict process isolation specs and scrubs sensitive environment variables.
#[derive(Debug, Clone)]
pub struct OsSandboxEngine {
    profile: SandboxProfile,
}

impl OsSandboxEngine {
    /// Validates sandbox profile invariants and constructs an engine instance.
    pub fn new(profile: SandboxProfile) -> Result<Self> {
        if !profile.workspace_root.is_absolute() {
            return Err(SecuritySandboxError::InvalidState(
                "sandbox workspace_root must be an absolute path".to_owned(),
            ));
        }
        if profile.limits.max_memory_mb == 0 || profile.limits.max_processes == 0 {
            return Err(SecuritySandboxError::InvalidState(
                "sandbox resource limits must be greater than zero".to_owned(),
            ));
        }
        Ok(Self { profile })
    }

    /// Compiles a hardened launch specification using Linux `bwrap` arguments and env allowlisting.
    pub fn compile_linux_bwrap(
        &self,
        program: &str,
        args: &[String],
        ambient_env: &BTreeMap<String, String>,
    ) -> Result<SandboxedCommandSpec> {
        validate_program(program)?;
        let mut bwrap_args = vec![
            "--die-with-parent".to_owned(),
            "--new-session".to_owned(),
            "--unshare-ipc".to_owned(),
            "--unshare-pid".to_owned(),
            "--unshare-uts".to_owned(),
            "--proc".to_owned(),
            "/proc".to_owned(),
            "--dev".to_owned(),
            "/dev".to_owned(),
            "--tmpfs".to_owned(),
            "/tmp".to_owned(),
        ];

        if self.profile.network == NetworkPolicy::DenyAll {
            bwrap_args.push("--unshare-net".to_owned());
        }

        for ro in &self.profile.read_only_mounts {
            push_mount(&mut bwrap_args, "--ro-bind", ro)?;
        }

        push_mount(&mut bwrap_args, "--bind", &self.profile.workspace_root)?;
        for rw in &self.profile.writable_mounts {
            push_mount(&mut bwrap_args, "--bind", rw)?;
        }

        bwrap_args.push("--chdir".to_owned());
        bwrap_args.push(self.profile.workspace_root.display().to_string());
        bwrap_args.push("--".to_owned());
        bwrap_args.push(program.to_owned());
        bwrap_args.extend(args.iter().cloned());

        let filtered_env = self.filter_env(ambient_env);
        debug!(
            target: "security_sandbox",
            program,
            kept_env = filtered_env.len(),
            network = ?self.profile.network,
            "compiled bwrap sandbox command"
        );
        Ok(SandboxedCommandSpec {
            wrapper_program: "bwrap".to_owned(),
            wrapper_args: bwrap_args,
            target_program: program.to_owned(),
            target_args: args.to_vec(),
            filtered_env,
            limits: self.profile.limits,
        })
    }

    /// Generates a restrictive macOS Seatbelt (`sandbox-exec -p`) profile string.
    #[must_use]
    pub fn render_macos_seatbelt(&self) -> String {
        let mut lines = vec![
            "(version 1)".to_owned(),
            "(deny default)".to_owned(),
            "(allow process-exec process-fork)".to_owned(),
            "(allow sysctl-read)".to_owned(),
        ];

        match &self.profile.network {
            NetworkPolicy::DenyAll => {}
            NetworkPolicy::LoopbackOnly => {
                lines.push("(allow network* (local ip \"localhost:*\"))".to_owned());
            }
            NetworkPolicy::AllowHosts(_) => {
                lines.push("(allow network-outbound)".to_owned());
            }
        }

        for ro in &self.profile.read_only_mounts {
            lines.push(format!(
                "(allow file-read* (subpath \"{}\"))",
                escape_seatbelt_path(ro)
            ));
        }

        lines.push(format!(
            "(allow file-read* file-write* (subpath \"{}\"))",
            escape_seatbelt_path(&self.profile.workspace_root)
        ));
        for rw in &self.profile.writable_mounts {
            lines.push(format!(
                "(allow file-read* file-write* (subpath \"{}\"))",
                escape_seatbelt_path(rw)
            ));
        }
        lines.join("\n")
    }

    /// Retains only explicitly allowlisted environment variables and rejects secret-like names.
    #[must_use]
    pub fn filter_env(&self, ambient_env: &BTreeMap<String, String>) -> BTreeMap<String, String> {
        ambient_env
            .iter()
            .filter(|(k, _)| {
                self.profile.env_allowlist.iter().any(|allowed| allowed == *k)
                    && !looks_sensitive_env_key(k)
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

fn validate_program(program: &str) -> Result<()> {
    if program.trim().is_empty() || program.contains('\0') {
        return Err(SecuritySandboxError::InvalidState(
            "sandbox target program name is invalid".to_owned(),
        ));
    }
    Ok(())
}

fn push_mount(args: &mut Vec<String>, flag: &str, path: &Path) -> Result<()> {
    if !path.is_absolute() {
        return Err(SecuritySandboxError::InvalidState(format!(
            "sandbox mount path '{}' must be absolute",
            path.display()
        )));
    }
    let rendered = path.display().to_string();
    args.push(flag.to_owned());
    args.push(rendered.clone());
    args.push(rendered);
    Ok(())
}

fn escape_seatbelt_path(path: &Path) -> String {
    path.display().to_string().replace('\\', "\\\\").replace('"', "\\\"")
}

fn looks_sensitive_env_key(key: &str) -> bool {
    let upper = key.to_uppercase();
    upper.contains("SECRET")
        || upper.contains("TOKEN")
        || upper.contains("API_KEY")
        || upper.contains("PASSWORD")
        || upper.contains("PRIVATE_KEY")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_bwrap_spec_seatbelt_profile_and_scrubs_secrets() -> Result<()> {
        let engine = OsSandboxEngine::new(SandboxProfile {
            workspace_root: PathBuf::from("/workspace/app"),
            read_only_mounts: vec![PathBuf::from("/usr"), PathBuf::from("/lib")],
            writable_mounts: Vec::new(),
            env_allowlist: vec!["PATH".to_owned(), "LANG".to_owned(), "OPENAI_API_KEY".to_owned()],
            network: NetworkPolicy::DenyAll,
            limits: ResourceLimits::default(),
        })?;

        let mut env = BTreeMap::new();
        env.insert("PATH".to_owned(), "/usr/bin".to_owned());
        env.insert("OPENAI_API_KEY".to_owned(), "sk-secret".to_owned());
        env.insert("AWS_SECRET_ACCESS_KEY".to_owned(), "hidden".to_owned());

        let spec = engine.compile_linux_bwrap("cargo", &["check".to_owned()], &env)?;
        assert!(spec.wrapper_args.contains(&"--unshare-net".to_owned()));
        assert_eq!(spec.filtered_env.get("PATH").map(String::as_str), Some("/usr/bin"));
        assert!(!spec.filtered_env.contains_key("OPENAI_API_KEY"));
        assert!(!spec.filtered_env.contains_key("AWS_SECRET_ACCESS_KEY"));

        let seatbelt = engine.render_macos_seatbelt();
        assert!(seatbelt.contains("(deny default)"));
        assert!(seatbelt.contains("/workspace/app"));
        assert!(!seatbelt.contains("allow network-outbound"));
        Ok(())
    }
}
