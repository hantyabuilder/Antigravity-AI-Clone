//! Module `git_vcs_engine::hooks::hooks_types`.
//!
//! Domain responsibility: repository hook suite configuration, per-rule enable/fail
//! overrides, timing telemetry, and policy gates governing shadow checkpoints and
//! worktree merges.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::error::{GitVcsEngineError, Result};

use super::hooks_engine::{HookReport, HookStage};

/// Severity behavior when a configured validation hook reports a violation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookFailureMode {
    #[default]
    Block,
    WarnOnly,
    Disabled,
}

/// Rule-level configuration descriptor loaded from workspace VCS settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookRuleConfig {
    pub rule_name: String,
    pub stages: Vec<HookStage>,
    pub failure_mode: HookFailureMode,
    pub max_file_bytes: Option<usize>,
}

/// Execution telemetry recorded for a single hook rule invocation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookRuleTiming {
    pub rule_name: String,
    pub stage: HookStage,
    pub duration_ms: u64,
    pub blocked: bool,
}

/// Complete hook policy controlling automatic shadow checkpoints and branch merges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HookSuiteConfig {
    pub rules: Vec<HookRuleConfig>,
    pub fail_fast: bool,
    pub timeout_ms: u64,
    pub exempt_paths: BTreeSet<String>,
}

impl Default for HookSuiteConfig {
    fn default() -> Self {
        Self {
            rules: vec![
                HookRuleConfig {
                    rule_name: "conflict-marker-guard".to_owned(),
                    stages: vec![HookStage::PreCheckpoint, HookStage::PreWorktreeMerge],
                    failure_mode: HookFailureMode::Block,
                    max_file_bytes: None,
                },
                HookRuleConfig {
                    rule_name: "max-file-size".to_owned(),
                    stages: vec![HookStage::PreCheckpoint],
                    failure_mode: HookFailureMode::Block,
                    max_file_bytes: Some(8 * 1024 * 1024),
                },
            ],
            fail_fast: true,
            timeout_ms: 5_000,
            exempt_paths: BTreeSet::new(),
        }
    }
}

impl HookSuiteConfig {
    /// Validates non-zero timeout and non-empty rule names.
    pub fn validate(&self) -> Result<()> {
        if self.timeout_ms == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "hook suite timeout_ms must be greater than zero".to_owned(),
            ));
        }
        for rule in &self.rules {
            if rule.rule_name.trim().is_empty() || rule.stages.is_empty() {
                return Err(GitVcsEngineError::InvalidState(
                    "hook rule_name cannot be empty and must bind to at least one stage".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Converts an aggregate [`HookReport`] into a typed `Result` blocking on errors.
    pub fn enforce_report(report: &HookReport) -> Result<()> {
        if report.is_allowed() {
            Ok(())
        } else {
            Err(GitVcsEngineError::InvalidState(format!(
                "VCS hook stage {:?} blocked by: {}",
                report.stage,
                report.blockers.join("; ")
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_hook_suite_and_enforces_reports() -> Result<()> {
        HookSuiteConfig::default().validate()?;

        let allowed = HookReport {
            stage: HookStage::PreCheckpoint,
            warnings: vec!["large test fixture".to_owned()],
            blockers: Vec::new(),
        };
        HookSuiteConfig::enforce_report(&allowed)?;

        let blocked = HookReport {
            stage: HookStage::PreWorktreeMerge,
            warnings: Vec::new(),
            blockers: vec!["unresolved conflict marker in src/lib.rs".to_owned()],
        };
        assert!(HookSuiteConfig::enforce_report(&blocked).is_err());
        Ok(())
    }
}
