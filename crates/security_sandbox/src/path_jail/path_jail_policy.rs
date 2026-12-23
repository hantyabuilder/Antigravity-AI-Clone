//! Module `security_sandbox::path_jail::path_jail_policy`.
//!
//! Domain responsibility: workspace filesystem access policy rules distinguishing
//! read-only vs read-write subtrees, blocked dotfile/credential patterns, and
//! symlink traversal verdicts before disk I/O.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Result, SecuritySandboxError};
use crate::path_jail::path_jail_audit::{JailAuditVerdict, PathJailOperation};
use crate::path_jail::path_jail_normalize::normalize_for_jail;

/// Declarative path-access policy protecting workspace roots and sensitive files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathJailPolicy {
    pub workspace_root: String,
    pub allow_read_outside_root: Vec<String>,
    pub protected_write_subpaths: Vec<String>,
    pub blocked_filenames: Vec<String>,
    pub max_relative_depth: usize,
}

impl PathJailPolicy {
    /// Creates a restrictive default policy anchored at `workspace_root`.
    pub fn for_workspace(workspace_root: impl Into<String>) -> Result<Self> {
        let root = workspace_root.into();
        if root.trim().is_empty() {
            return Err(SecuritySandboxError::InvalidState(
                "workspace_root cannot be empty".to_owned(),
            ));
        }
        Ok(Self {
            workspace_root: root,
            allow_read_outside_root: Vec::new(),
            protected_write_subpaths: vec![".git/".to_owned(), ".env".to_owned()],
            blocked_filenames: vec![
                ".env".to_owned(),
                ".env.local".to_owned(),
                "id_rsa".to_owned(),
                "id_ed25519".to_owned(),
            ],
            max_relative_depth: 32,
        })
    }

    /// Evaluates whether `candidate` is authorized for `op` under this jail policy.
    #[must_use]
    pub fn evaluate_access(&self, candidate: &Path, op: PathJailOperation) -> JailAuditVerdict {
        let root = Path::new(&self.workspace_root);
        let Ok(norm) = normalize_for_jail(root, candidate) else {
            return JailAuditVerdict::DeniedTraversalEscape;
        };

        if norm.depth > self.max_relative_depth {
            return JailAuditVerdict::DeniedOutsideWorkspace;
        }

        let basename = norm
            .relative_unix
            .rsplit('/')
            .next()
            .unwrap_or(&norm.relative_unix);
        if self.blocked_filenames.iter().any(|f| f == basename) {
            return JailAuditVerdict::DeniedProtectedConfig;
        }

        if matches!(
            op,
            PathJailOperation::WriteFile
                | PathJailOperation::CreateDir
                | PathJailOperation::RemoveEntry
        ) && self
            .protected_write_subpaths
            .iter()
            .any(|prefix| norm.relative_unix.starts_with(prefix))
        {
            return JailAuditVerdict::DeniedProtectedConfig;
        }

        JailAuditVerdict::Allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_traversal_and_protected_file_rules() -> Result<()> {
        let policy = PathJailPolicy::for_workspace("/workspace/antigravity")?;

        assert_eq!(
            policy.evaluate_access(
                Path::new("crates/editor_core/src/lib.rs"),
                PathJailOperation::WriteFile
            ),
            JailAuditVerdict::Allowed
        );
        assert_eq!(
            policy.evaluate_access(Path::new("../../etc/passwd"), PathJailOperation::ReadFile),
            JailAuditVerdict::DeniedTraversalEscape
        );
        assert_eq!(
            policy.evaluate_access(Path::new(".env"), PathJailOperation::ReadFile),
            JailAuditVerdict::DeniedProtectedConfig
        );
        assert_eq!(
            policy.evaluate_access(Path::new(".git/config"), PathJailOperation::WriteFile),
            JailAuditVerdict::DeniedProtectedConfig
        );
        Ok(())
    }
}
