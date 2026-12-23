//! Module `security_sandbox::path_jail::path_jail_config`.
//!
//! Domain responsibility: declarative configuration, protected-subpath rules,
//! blocked file extension policies, and access-mode validation for the
//! workspace path jail.

use crate::error::{Result, SecuritySandboxError};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tracing::debug;

/// File-system operation requested against a jailed path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JailAccessMode {
    ReadOnly,
    ReadWrite,
    AppendOnly,
}

/// Protection rule guarding sensitive subpaths inside an otherwise writable repo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectedSubpathRule {
    /// Relative path prefix (e.g. `.git/hooks`, `.env`).
    pub relative_prefix: String,
    /// Human-readable rationale emitted on violation.
    pub reason: String,
    /// Whether read-only access remains permitted while writes are denied.
    pub allow_read: bool,
}

/// Complete policy configuration governing workspace path containment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathJailConfig {
    pub workspace_root: PathBuf,
    pub allow_hidden_agents_dir: bool,
    pub follow_internal_symlinks: bool,
    pub max_symlink_hops: usize,
    pub max_path_bytes: usize,
    pub blocked_extensions: Vec<String>,
    pub protected_subpaths: Vec<ProtectedSubpathRule>,
}

impl PathJailConfig {
    /// Builds a strict default jail configuration anchored at `workspace_root`.
    #[must_use]
    pub fn strict_default(workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            workspace_root: workspace_root.into(),
            allow_hidden_agents_dir: true,
            follow_internal_symlinks: true,
            max_symlink_hops: 16,
            max_path_bytes: 4096,
            blocked_extensions: vec![
                "pem".to_owned(),
                "key".to_owned(),
                "p12".to_owned(),
                "pfx".to_owned(),
            ],
            protected_subpaths: vec![
                ProtectedSubpathRule {
                    relative_prefix: ".git/hooks".to_owned(),
                    reason: "modifying git hooks could execute arbitrary code".to_owned(),
                    allow_read: true,
                },
                ProtectedSubpathRule {
                    relative_prefix: ".git/config".to_owned(),
                    reason: "modifying git config could alter remotes or filters".to_owned(),
                    allow_read: true,
                },
                ProtectedSubpathRule {
                    relative_prefix: ".env".to_owned(),
                    reason: "environment secret files are protected from agent access".to_owned(),
                    allow_read: false,
                },
            ],
        }
    }

    /// Validates configuration bounds and rule sanity.
    pub fn validate(&self) -> Result<()> {
        if self.workspace_root.as_os_str().is_empty() {
            return Err(SecuritySandboxError::InvalidState(
                "workspace_root cannot be empty".to_owned(),
            ));
        }
        if self.max_symlink_hops == 0 {
            return Err(SecuritySandboxError::InvalidState(
                "max_symlink_hops must be greater than zero".to_owned(),
            ));
        }
        if self.max_path_bytes < 64 {
            return Err(SecuritySandboxError::InvalidState(
                "max_path_bytes must be at least 64 bytes".to_owned(),
            ));
        }
        for rule in &self.protected_subpaths {
            if rule.relative_prefix.trim().is_empty() {
                return Err(SecuritySandboxError::InvalidState(
                    "protected_subpaths entry cannot have empty relative_prefix".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Evaluates whether a workspace-relative path is permitted under `mode`.
    pub fn check_relative_policy(&self, relative: &Path, mode: JailAccessMode) -> Result<()> {
        let rendered = relative.to_string_lossy();
        if rendered.len() > self.max_path_bytes {
            return Err(SecuritySandboxError::Protocol(format!(
                "path length ({}) exceeds max_path_bytes ({})",
                rendered.len(),
                self.max_path_bytes
            )));
        }

        let normalized = rendered.replace('\\', "/");
        if !self.allow_hidden_agents_dir
            && (normalized == ".agents" || normalized.starts_with(".agents/"))
        {
            return Err(SecuritySandboxError::InvalidState(
                "access to .agents directory is disabled by policy".to_owned(),
            ));
        }

        if let Some(ext) = relative.extension().and_then(|e| e.to_str()) {
            let lower = ext.to_ascii_lowercase();
            if self.blocked_extensions.iter().any(|b| b == &lower) {
                return Err(SecuritySandboxError::InvalidState(format!(
                    "extension '.{lower}' is blocked by security policy"
                )));
            }
        }

        for rule in &self.protected_subpaths {
            let prefix = rule.relative_prefix.trim_end_matches('/');
            let matches_prefix =
                normalized == prefix || normalized.starts_with(&format!("{prefix}/"));
            let matches_dotenv = prefix == ".env" && normalized.starts_with(".env.");
            if matches_prefix || matches_dotenv {
                let denied = match mode {
                    JailAccessMode::ReadOnly => !rule.allow_read,
                    JailAccessMode::ReadWrite | JailAccessMode::AppendOnly => true,
                };
                if denied {
                    return Err(SecuritySandboxError::InvalidState(format!(
                        "protected path '{}': {}",
                        normalized, rule.reason
                    )));
                }
            }
        }

        debug!(
            target: "security_sandbox",
            path = %normalized,
            ?mode,
            "path allowed by PathJailConfig"
        );
        Ok(())
    }
}

/// Fluent builder for constructing a validated [`PathJailConfig`].
#[derive(Debug, Clone)]
pub struct PathJailConfigBuilder {
    config: PathJailConfig,
}

impl PathJailConfigBuilder {
    /// Starts from [`PathJailConfig::strict_default`].
    #[must_use]
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            config: PathJailConfig::strict_default(workspace_root),
        }
    }

    /// Toggles access to `.agents/`.
    pub fn allow_hidden_agents_dir(&mut self, allow: bool) -> &mut Self {
        self.config.allow_hidden_agents_dir = allow;
        self
    }

    /// Sets maximum symlink hops.
    pub fn max_symlink_hops(&mut self, hops: usize) -> &mut Self {
        self.config.max_symlink_hops = hops;
        self
    }

    /// Adds a blocked lowercase extension without leading dot.
    pub fn block_extension(&mut self, ext: impl Into<String>) -> &mut Self {
        let normalized = ext.into().trim_start_matches('.').to_ascii_lowercase();
        if !normalized.is_empty() && !self.config.blocked_extensions.contains(&normalized) {
            self.config.blocked_extensions.push(normalized);
        }
        self
    }

    /// Appends a custom protected subpath rule.
    pub fn protect_subpath(&mut self, rule: ProtectedSubpathRule) -> &mut Self {
        self.config.protected_subpaths.push(rule);
        self
    }

    /// Validates and returns the completed [`PathJailConfig`].
    pub fn build(self) -> Result<PathJailConfig> {
        self.config.validate()?;
        Ok(self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_protected_subpaths_and_blocked_extensions() -> Result<()> {
        let mut builder = PathJailConfigBuilder::new("/workspace/antigravity");
        builder.block_extension(".sqlite");
        let cfg = builder.build()?;

        assert!(cfg
            .check_relative_policy(Path::new("crates/editor_core/src/lib.rs"), JailAccessMode::ReadWrite)
            .is_ok());
        assert!(cfg
            .check_relative_policy(Path::new(".git/hooks/pre-commit"), JailAccessMode::ReadOnly)
            .is_ok());
        assert!(cfg
            .check_relative_policy(Path::new(".git/hooks/pre-commit"), JailAccessMode::ReadWrite)
            .is_err());
        assert!(cfg
            .check_relative_policy(Path::new(".env.local"), JailAccessMode::ReadOnly)
            .is_err());
        assert!(cfg
            .check_relative_policy(Path::new("secrets/tls.pem"), JailAccessMode::ReadOnly)
            .is_err());
        assert!(cfg
            .check_relative_policy(Path::new("local.sqlite"), JailAccessMode::ReadWrite)
            .is_err());
        Ok(())
    }

    #[test]
    fn rejects_invalid_config_bounds() {
        let mut builder = PathJailConfigBuilder::new("");
        assert!(builder.max_symlink_hops(0).clone().build().is_err());
    }
}
