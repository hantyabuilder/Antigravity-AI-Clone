//! Pre-checkpoint and patch validation hooks guarding automatic shadow commits and merges.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GitVcsEngineError, Result};

/// Lifecycle checkpoint at which validation hooks execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookStage {
    PreCheckpoint,
    PostCheckpoint,
    PreWorktreeMerge,
}

/// Snapshot of staged changes supplied to each hook rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookContext {
    pub stage: HookStage,
    pub branch: String,
    pub files: Vec<HookFileChange>,
}

/// Single changed file inspected by validation hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookFileChange {
    pub path: String,
    pub byte_size: usize,
    pub added_content: String,
}

/// Decision returned by a single validation hook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookVerdict {
    Allow,
    Warn { rule: String, message: String },
    Block { rule: String, message: String },
}

/// Aggregate result across all hooks executed for a given [`HookContext`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookReport {
    pub stage: HookStage,
    pub warnings: Vec<String>,
    pub blockers: Vec<String>,
}

impl HookReport {
    /// Returns `true` when no rule emitted a blocking verdict.
    #[must_use]
    pub fn is_allowed(&self) -> bool {
        self.blockers.is_empty()
    }
}

/// Validation rule interface implemented by built-in and custom repository hooks.
pub trait HookRule: Send + Sync {
    fn name(&self) -> &str;
    fn evaluate(&self, ctx: &HookContext) -> HookVerdict;
}

/// Built-in hook blocking unresolved Git conflict markers from entering checkpoints.
#[derive(Debug, Default, Clone, Copy)]
pub struct ConflictMarkerHook;

impl HookRule for ConflictMarkerHook {
    fn name(&self) -> &str {
        "conflict-marker-guard"
    }

    fn evaluate(&self, ctx: &HookContext) -> HookVerdict {
        for file in &ctx.files {
            for line in file.added_content.lines() {
                if line.starts_with("<<<<<<< ")
                    || line.starts_with(">>>>>>> ")
                    || line.trim() == "======="
                {
                    return HookVerdict::Block {
                        rule: self.name().to_owned(),
                        message: format!("unresolved conflict marker in '{}'", file.path),
                    };
                }
            }
        }
        HookVerdict::Allow
    }
}

/// Built-in hook blocking oversized blobs from bloating shadow checkpoint refs.
#[derive(Debug, Clone, Copy)]
pub struct MaxFileSizeHook {
    pub max_bytes: usize,
}

impl HookRule for MaxFileSizeHook {
    fn name(&self) -> &str {
        "max-file-size"
    }

    fn evaluate(&self, ctx: &HookContext) -> HookVerdict {
        for file in &ctx.files {
            if file.byte_size > self.max_bytes {
                return HookVerdict::Block {
                    rule: self.name().to_owned(),
                    message: format!(
                        "file '{}' ({} bytes) exceeds limit ({} bytes)",
                        file.path, file.byte_size, self.max_bytes
                    ),
                };
            }
        }
        HookVerdict::Allow
    }
}

/// Built-in hook blocking commits targeting sensitive credential files.
#[derive(Debug, Clone)]
pub struct ForbiddenPathHook {
    pub forbidden_suffixes: Vec<String>,
}

impl HookRule for ForbiddenPathHook {
    fn name(&self) -> &str {
        "forbidden-path"
    }

    fn evaluate(&self, ctx: &HookContext) -> HookVerdict {
        for file in &ctx.files {
            if self
                .forbidden_suffixes
                .iter()
                .any(|suffix| file.path.ends_with(suffix))
            {
                return HookVerdict::Block {
                    rule: self.name().to_owned(),
                    message: format!("refusing to checkpoint restricted path '{}'", file.path),
                };
            }
        }
        HookVerdict::Allow
    }
}

/// Executes registered validation hooks sequentially and aggregates warnings/blockers.
#[derive(Default)]
pub struct HooksEngine {
    rules: Vec<Box<dyn HookRule>>,
}

impl std::fmt::Debug for HooksEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.rules.iter().map(|r| r.name()).collect();
        f.debug_struct("HooksEngine").field("rules", &names).finish()
    }
}

impl HooksEngine {
    /// Creates an empty hooks runner.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a runner preloaded with standard conflict, size, and credential-path guards.
    #[must_use]
    pub fn with_defaults(max_file_bytes: usize) -> Self {
        let mut engine = Self::new();
        engine.register(Box::new(ConflictMarkerHook));
        engine.register(Box::new(MaxFileSizeHook {
            max_bytes: max_file_bytes,
        }));
        engine.register(Box::new(ForbiddenPathHook {
            forbidden_suffixes: vec![
                ".env".to_owned(),
                ".pem".to_owned(),
                ".key".to_owned(),
                "id_rsa".to_owned(),
            ],
        }));
        engine
    }

    /// Registers an additional custom validation rule.
    pub fn register(&mut self, rule: Box<dyn HookRule>) {
        self.rules.push(rule);
    }

    /// Runs all registered rules and returns the combined report.
    #[must_use]
    pub fn run(&self, ctx: &HookContext) -> HookReport {
        let mut warnings = Vec::new();
        let mut blockers = Vec::new();

        for rule in &self.rules {
            match rule.evaluate(ctx) {
                HookVerdict::Allow => {}
                HookVerdict::Warn { rule, message } => {
                    warnings.push(format!("[{rule}] {message}"));
                }
                HookVerdict::Block { rule, message } => {
                    blockers.push(format!("[{rule}] {message}"));
                }
            }
        }

        debug!(
            target: "git_vcs_engine",
            stage = ?ctx.stage,
            warnings = warnings.len(),
            blockers = blockers.len(),
            "executed VCS validation hooks"
        );
        HookReport {
            stage: ctx.stage,
            warnings,
            blockers,
        }
    }

    /// Runs all hooks and converts any blocker into an explicit [`GitVcsEngineError`].
    pub fn enforce(&self, ctx: &HookContext) -> Result<HookReport> {
        let report = self.run(ctx);
        if !report.is_allowed() {
            return Err(GitVcsEngineError::InvalidState(report.blockers.join("; ")));
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_conflict_markers_oversized_files_and_env_secrets() {
        let hooks = HooksEngine::with_defaults(1_024);
        let ctx = HookContext {
            stage: HookStage::PreCheckpoint,
            branch: "main".to_owned(),
            files: vec![
                HookFileChange {
                    path: "src/lib.rs".to_owned(),
                    byte_size: 200,
                    added_content: "<<<<<<< HEAD\nfn a(){}\n".to_owned(),
                },
                HookFileChange {
                    path: "target/blob.bin".to_owned(),
                    byte_size: 4_096,
                    added_content: String::new(),
                },
                HookFileChange {
                    path: "config/.env".to_owned(),
                    byte_size: 32,
                    added_content: "KEY=val\n".to_owned(),
                },
            ],
        };

        let report = hooks.run(&ctx);
        assert!(!report.is_allowed());
        assert_eq!(report.blockers.len(), 3);
        assert!(hooks.enforce(&ctx).is_err());
    }
}
