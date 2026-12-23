//! Module `security_sandbox::path_jail::path_jail_normalize`.
//!
//! Domain responsibility: lexical path canonicalization without filesystem I/O,
//! separating Windows/Unix separator quirks, stripping redundant `.` segments,
//! rejecting parent-directory escapes (`..`) above the virtual jail root, and
//! rejecting NUL bytes or control characters before symlink resolution.

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{Result, SecuritySandboxError};

/// Classification produced after lexically normalizing an untrusted path candidate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedJailPath {
    pub relative_unix: String,
    pub depth: usize,
    pub resolved_inside_root: PathBuf,
}

/// Validates and lexically normalizes `candidate` relative to `workspace_root` without touching disk.
pub fn normalize_for_jail(workspace_root: &Path, candidate: &Path) -> Result<NormalizedJailPath> {
    if workspace_root.as_os_str().is_empty() {
        return Err(SecuritySandboxError::InvalidState(
            "workspace_root cannot be empty".to_owned(),
        ));
    }
    let raw = candidate.to_string_lossy();
    reject_control_chars(&raw)?;

    let relative_candidate = if candidate.is_absolute() {
        strip_root_prefix(workspace_root, candidate)?
    } else {
        candidate.to_path_buf()
    };

    let stack = fold_components(&relative_candidate)?;
    let depth = stack.len();
    let relative_unix = if stack.is_empty() {
        ".".to_owned()
    } else {
        stack.join("/")
    };

    let mut resolved = workspace_root.to_path_buf();
    for seg in &stack {
        resolved.push(seg);
    }

    debug!(
        target: "security_sandbox",
        relative = %relative_unix,
        depth,
        "lexically normalized candidate jail path"
    );

    Ok(NormalizedJailPath {
        relative_unix,
        depth,
        resolved_inside_root: resolved,
    })
}

/// Converts mixed Windows/Unix separators into forward slashes for policy matching.
#[must_use]
pub fn to_forward_slashes(raw: &str) -> String {
    raw.replace('\\', "/")
}

fn reject_control_chars(raw: &str) -> Result<()> {
    for ch in raw.chars() {
        if ch == '\0' || ch.is_control() {
            return Err(SecuritySandboxError::Protocol(
                "path contains forbidden NUL or control character".to_owned(),
            ));
        }
    }
    Ok(())
}

fn strip_root_prefix(workspace_root: &Path, candidate: &Path) -> Result<PathBuf> {
    let root_norm = fold_components_allow_root(workspace_root)?;
    let cand_norm = fold_components_allow_root(candidate)?;
    if cand_norm.len() < root_norm.len() || cand_norm[..root_norm.len()] != root_norm[..] {
        return Err(SecuritySandboxError::Protocol(format!(
            "absolute path '{}' escapes workspace root '{}'",
            candidate.display(),
            workspace_root.display()
        )));
    }
    let mut rel = PathBuf::new();
    for seg in &cand_norm[root_norm.len()..] {
        rel.push(seg);
    }
    Ok(rel)
}

fn fold_components_allow_root(path: &Path) -> Result<Vec<String>> {
    let mut stack = Vec::new();
    for comp in path.components() {
        match comp {
            Component::Prefix(p) => stack.push(p.as_os_str().to_string_lossy().into_owned()),
            Component::RootDir => stack.push("/".to_owned()),
            Component::CurDir => {}
            Component::ParentDir => {
                if stack.len() <= 1 {
                    return Err(SecuritySandboxError::Protocol(
                        "path traverses above filesystem root".to_owned(),
                    ));
                }
                stack.pop();
            }
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s.contains('\\') {
                    for part in s.split('\\').filter(|p| !p.is_empty() && *p != ".") {
                        if part == ".." {
                            if stack.len() <= 1 {
                                return Err(SecuritySandboxError::Protocol(
                                    "path escapes root via backslash traversal".to_owned(),
                                ));
                            }
                            stack.pop();
                        } else {
                            stack.push(part.to_owned());
                        }
                    }
                } else {
                    stack.push(s.into_owned());
                }
            }
        }
    }
    Ok(stack)
}

fn fold_components(relative: &Path) -> Result<Vec<String>> {
    let mut stack: Vec<String> = Vec::new();
    let unified = to_forward_slashes(&relative.to_string_lossy());
    for part in unified.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if stack.pop().is_none() {
                    return Err(SecuritySandboxError::Protocol(format!(
                        "relative path '{}' traverses above workspace root",
                        relative.display()
                    )));
                }
            }
            seg => stack.push(seg.to_owned()),
        }
    }
    Ok(stack)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_internal_dots_and_rejects_escapes() -> Result<()> {
        let root = Path::new("/workspace/repo");
        let ok = normalize_for_jail(root, Path::new("crates/./editor_core/../llm_router/src/lib.rs"))?;
        assert_eq!(ok.relative_unix, "crates/llm_router/src/lib.rs");
        assert_eq!(ok.depth, 4);

        let abs_ok = normalize_for_jail(root, Path::new("/workspace/repo/src/../Cargo.toml"))?;
        assert_eq!(abs_ok.relative_unix, "Cargo.toml");

        assert!(normalize_for_jail(root, Path::new("../etc/passwd")).is_err());
        assert!(normalize_for_jail(root, Path::new("/etc/passwd")).is_err());
        assert!(normalize_for_jail(root, Path::new("bad\0path")).is_err());
        Ok(())
    }
}
