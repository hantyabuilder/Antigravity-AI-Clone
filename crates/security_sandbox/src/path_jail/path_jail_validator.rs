//! Canonical workspace path jail guarding against traversal and symlink escapes.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::{Result, SecuritySandboxError};

/// Enforces strict containment of agent file operations inside an approved workspace root.
#[derive(Debug, Clone)]
pub struct PathJailValidator {
    canonical_root: PathBuf,
    allow_hidden_agents_dir: bool,
}

impl PathJailValidator {
    /// Creates a new path jail rooted at an existing directory.
    pub fn new(workspace_root: &Path, allow_hidden_agents_dir: bool) -> Result<Self> {
        let canonical_root = fs::canonicalize(workspace_root).map_err(|err| {
            SecuritySandboxError::InvalidState(format!(
                "workspace root '{}' cannot be canonicalized: {err}",
                workspace_root.display()
            ))
        })?;
        if !canonical_root.is_dir() {
            return Err(SecuritySandboxError::InvalidState(format!(
                "workspace root '{}' is not a directory",
                canonical_root.display()
            )));
        }
        Ok(Self {
            canonical_root,
            allow_hidden_agents_dir,
        })
    }

    /// Validates and resolves `candidate` relative to the jail root, rejecting escapes.
    pub fn resolve(&self, candidate: &Path) -> Result<PathBuf> {
        let raw_str = candidate.to_string_lossy();
        if raw_str.contains('\0') {
            return Err(SecuritySandboxError::Protocol(
                "path contains forbidden null byte".to_owned(),
            ));
        }

        let joined = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            self.canonical_root.join(candidate)
        };

        let normalized = lexical_normalize(&joined);
        if !normalized.starts_with(&self.canonical_root) {
            return Err(SecuritySandboxError::InvalidState(format!(
                "path '{}' escapes workspace root '{}'",
                candidate.display(),
                self.canonical_root.display()
            )));
        }

        // Canonicalize the deepest existing ancestor to defeat symlink escapes on new files.
        let mut probe = normalized.as_path();
        let mut tail = Vec::new();
        while !probe.exists() {
            if let Some(name) = probe.file_name() {
                tail.push(name.to_os_string());
            }
            match probe.parent() {
                Some(parent) => probe = parent,
                None => break,
            }
        }

        let canonical_ancestor = fs::canonicalize(probe)?;
        if !canonical_ancestor.starts_with(&self.canonical_root) {
            return Err(SecuritySandboxError::InvalidState(format!(
                "symlink target '{}' escapes workspace root",
                canonical_ancestor.display()
            )));
        }

        let mut resolved = canonical_ancestor;
        for segment in tail.into_iter().rev() {
            resolved.push(segment);
        }

        if !self.allow_hidden_agents_dir {
            let rel = resolved.strip_prefix(&self.canonical_root).unwrap_or(&resolved);
            if rel.components().any(|c| c.as_os_str() == ".agents") {
                return Err(SecuritySandboxError::InvalidState(
                    "access to .agents directory is disabled by jail policy".to_owned(),
                ));
            }
        }

        Ok(resolved)
    }

    /// Returns the canonicalized workspace root path.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.canonical_root
    }
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(p) => out.push(p.as_os_str()),
            Component::RootDir => out.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(part) => out.push(part),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permits_in_bounds_and_rejects_parent_traversal() -> Result<()> {
        let base = std::env::temp_dir().join("antigravity_jail_test");
        let _ = fs::create_dir_all(&base);
        let jail = PathJailValidator::new(&base, true)?;

        let allowed = jail.resolve(Path::new("crates/editor_core/src/lib.rs"))?;
        assert!(allowed.starts_with(jail.root()));
        assert!(jail.resolve(Path::new("../../etc/passwd")).is_err());

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }
}
