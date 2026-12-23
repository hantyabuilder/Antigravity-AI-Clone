//! Module `security_sandbox::path_jail::path_jail_symlink`.
//!
//! Domain responsibility: component-by-component symlink hop inspector that
//! detects symlink escapes, loops, and dangling external targets inside a
//! workspace path jail.

use crate::error::{Result, SecuritySandboxError};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use tracing::debug;

/// Policy options governing symlink hop traversal inside the jail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymlinkInspectConfig {
    /// Maximum symlink indirections tolerated before aborting with a loop error.
    pub max_symlink_hops: usize,
    /// Allows a non-existent leaf path when all existing parent hops remain jailed.
    pub allow_dangling_leaf: bool,
    /// Rejects any symlink whose target escapes the jail root even if chained back in.
    pub reject_intermediate_escapes: bool,
}

impl Default for SymlinkInspectConfig {
    fn default() -> Self {
        Self {
            max_symlink_hops: 16,
            allow_dangling_leaf: true,
            reject_intermediate_escapes: true,
        }
    }
}

/// Classification produced by [`PathJailSymlinkGuard::inspect`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SymlinkInspectionVerdict {
    Clean,
    ResolvedInsideRoot,
    EscapesRoot,
    LoopDetected,
    DanglingTarget,
}

/// Recorded symlink hop encountered during path resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymlinkHopRecord {
    pub hop_index: usize,
    pub link_path: PathBuf,
    pub raw_target: PathBuf,
    pub next_resolved: PathBuf,
}

/// Full forensic audit report returned by [`PathJailSymlinkGuard::inspect`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymlinkInspectionReport {
    pub canonical_root: PathBuf,
    pub candidate: PathBuf,
    pub resolved_path: PathBuf,
    pub verdict: SymlinkInspectionVerdict,
    pub hops: Vec<SymlinkHopRecord>,
}

/// Component-by-component symlink escape detector scoped to a canonical root.
#[derive(Debug, Clone)]
pub struct PathJailSymlinkGuard {
    canonical_root: PathBuf,
    config: SymlinkInspectConfig,
}

impl PathJailSymlinkGuard {
    /// Creates a guard anchored at `workspace_root` using `config`.
    pub fn new(workspace_root: &Path, config: SymlinkInspectConfig) -> Result<Self> {
        if config.max_symlink_hops == 0 {
            return Err(SecuritySandboxError::InvalidState(
                "max_symlink_hops must be greater than zero".to_owned(),
            ));
        }
        let canonical_root = fs::canonicalize(workspace_root).map_err(|err| {
            SecuritySandboxError::InvalidState(format!(
                "cannot canonicalize jail root '{}': {err}",
                workspace_root.display()
            ))
        })?;
        if !canonical_root.is_dir() {
            return Err(SecuritySandboxError::InvalidState(format!(
                "jail root '{}' must be an existing directory",
                canonical_root.display()
            )));
        }
        Ok(Self {
            canonical_root,
            config,
        })
    }

    /// Inspects `candidate` hop-by-hop and rejects escapes, loops, or null bytes.
    pub fn inspect(&self, candidate: &Path) -> Result<SymlinkInspectionReport> {
        let raw = candidate.to_string_lossy();
        if raw.contains('\0') {
            return Err(SecuritySandboxError::Protocol(
                "candidate path contains null byte".to_owned(),
            ));
        }

        let initial = if candidate.is_absolute() {
            lexical_normalize(candidate)
        } else {
            lexical_normalize(&self.canonical_root.join(candidate))
        };

        if !initial.starts_with(&self.canonical_root) {
            return Ok(SymlinkInspectionReport {
                canonical_root: self.canonical_root.clone(),
                candidate: candidate.to_path_buf(),
                resolved_path: initial,
                verdict: SymlinkInspectionVerdict::EscapesRoot,
                hops: Vec::new(),
            });
        }

        let mut current = initial;
        let mut hops = Vec::new();
        let mut visited_links: HashSet<PathBuf> = HashSet::new();

        'walk: loop {
            let rel = match current.strip_prefix(&self.canonical_root) {
                Ok(r) => r.to_path_buf(),
                Err(_) => {
                    return Ok(SymlinkInspectionReport {
                        canonical_root: self.canonical_root.clone(),
                        candidate: candidate.to_path_buf(),
                        resolved_path: current,
                        verdict: SymlinkInspectionVerdict::EscapesRoot,
                        hops,
                    });
                }
            };

            let mut probe = self.canonical_root.clone();
            let parts: Vec<_> = rel.components().collect();
            for (idx, comp) in parts.iter().enumerate() {
                let Component::Normal(segment) = comp else {
                    continue;
                };
                probe.push(segment);

                match fs::symlink_metadata(&probe) {
                    Ok(meta) => {
                        if meta.file_type().is_symlink() {
                            if visited_links.contains(&probe)
                                || hops.len() >= self.config.max_symlink_hops
                            {
                                return Ok(SymlinkInspectionReport {
                                    canonical_root: self.canonical_root.clone(),
                                    candidate: candidate.to_path_buf(),
                                    resolved_path: probe,
                                    verdict: SymlinkInspectionVerdict::LoopDetected,
                                    hops,
                                });
                            }
                            visited_links.insert(probe.clone());

                            let target = fs::read_link(&probe)?;
                            let target_base = probe
                                .parent()
                                .unwrap_or(&self.canonical_root)
                                .to_path_buf();
                            let expanded = if target.is_absolute() {
                                lexical_normalize(&target)
                            } else {
                                lexical_normalize(&target_base.join(&target))
                            };

                            let mut rebuilt = expanded;
                            for tail in &parts[(idx + 1)..] {
                                if let Component::Normal(tail_seg) = tail {
                                    rebuilt.push(tail_seg);
                                }
                            }
                            let next_resolved = lexical_normalize(&rebuilt);

                            hops.push(SymlinkHopRecord {
                                hop_index: hops.len() + 1,
                                link_path: probe.clone(),
                                raw_target: target,
                                next_resolved: next_resolved.clone(),
                            });

                            if self.config.reject_intermediate_escapes
                                && !next_resolved.starts_with(&self.canonical_root)
                            {
                                return Ok(SymlinkInspectionReport {
                                    canonical_root: self.canonical_root.clone(),
                                    candidate: candidate.to_path_buf(),
                                    resolved_path: next_resolved,
                                    verdict: SymlinkInspectionVerdict::EscapesRoot,
                                    hops,
                                });
                            }

                            current = next_resolved;
                            continue 'walk;
                        }
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                        let is_final = idx + 1 == parts.len();
                        if !is_final || !self.config.allow_dangling_leaf {
                            return Ok(SymlinkInspectionReport {
                                canonical_root: self.canonical_root.clone(),
                                candidate: candidate.to_path_buf(),
                                resolved_path: probe,
                                verdict: SymlinkInspectionVerdict::DanglingTarget,
                                hops,
                            });
                        }
                        break 'walk;
                    }
                    Err(err) => return Err(SecuritySandboxError::Io(err)),
                }
            }
            break 'walk;
        }

        let verdict = if hops.is_empty() {
            SymlinkInspectionVerdict::Clean
        } else {
            SymlinkInspectionVerdict::ResolvedInsideRoot
        };

        debug!(
            target: "security_sandbox",
            candidate = %candidate.display(),
            hops = hops.len(),
            ?verdict,
            "completed symlink inspection"
        );
        Ok(SymlinkInspectionReport {
            canonical_root: self.canonical_root.clone(),
            candidate: candidate.to_path_buf(),
            resolved_path: current,
            verdict,
            hops,
        })
    }

    /// Resolves `candidate` and returns an error if it escapes or loops.
    pub fn enforce(&self, candidate: &Path) -> Result<PathBuf> {
        let report = self.inspect(candidate)?;
        match report.verdict {
            SymlinkInspectionVerdict::Clean | SymlinkInspectionVerdict::ResolvedInsideRoot => {
                Ok(report.resolved_path)
            }
            SymlinkInspectionVerdict::EscapesRoot => Err(SecuritySandboxError::InvalidState(format!(
                "path '{}' escapes symlink jail root '{}'",
                candidate.display(),
                self.canonical_root.display()
            ))),
            SymlinkInspectionVerdict::LoopDetected => Err(SecuritySandboxError::InvalidState(format!(
                "symlink loop detected resolving '{}'",
                candidate.display()
            ))),
            SymlinkInspectionVerdict::DanglingTarget => {
                Err(SecuritySandboxError::NotFound(format!(
                    "dangling path '{}' rejected by symlink policy",
                    candidate.display()
                )))
            }
        }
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
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(1);

    fn temp_workspace(tag: &str) -> PathBuf {
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "antigravity_symlink_guard_{tag}_{}_{}",
            std::process::id(),
            id
        ))
    }

    #[test]
    fn allows_clean_paths_and_rejects_parent_escape() -> Result<()> {
        let root = temp_workspace("clean");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src"))?;
        fs::write(root.join("src/lib.rs"), b"pub fn ok() {}")?;

        let guard = PathJailSymlinkGuard::new(&root, SymlinkInspectConfig::default())?;
        let report = guard.inspect(Path::new("src/lib.rs"))?;
        assert_eq!(report.verdict, SymlinkInspectionVerdict::Clean);
        assert!(guard.enforce(Path::new("../outside.txt")).is_err());

        let _ = fs::remove_dir_all(&root);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn detects_escaping_and_looping_symlinks() -> Result<()> {
        use std::os::unix::fs::symlink;

        let root = temp_workspace("unix_sym");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("inner"))?;
        fs::write(root.join("inner/target.txt"), b"safe")?;

        symlink(root.join("inner/target.txt"), root.join("safe_link.txt"))?;
        symlink("/etc/passwd", root.join("escape_link.txt"))?;
        symlink(root.join("loop_b"), root.join("loop_a"))?;
        symlink(root.join("loop_a"), root.join("loop_b"))?;

        let guard = PathJailSymlinkGuard::new(&root, SymlinkInspectConfig::default())?;

        let safe = guard.inspect(Path::new("safe_link.txt"))?;
        assert_eq!(safe.verdict, SymlinkInspectionVerdict::ResolvedInsideRoot);
        assert_eq!(safe.hops.len(), 1);

        let escaped = guard.inspect(Path::new("escape_link.txt"))?;
        assert_eq!(escaped.verdict, SymlinkInspectionVerdict::EscapesRoot);
        assert!(guard.enforce(Path::new("escape_link.txt")).is_err());

        let looped = guard.inspect(Path::new("loop_a"))?;
        assert_eq!(looped.verdict, SymlinkInspectionVerdict::LoopDetected);

        let _ = fs::remove_dir_all(&root);
        Ok(())
    }
}
