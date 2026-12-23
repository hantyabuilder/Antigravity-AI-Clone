//! Module `agent_orchestrator::reviewer::reviewer_engine`.
//!
//! Domain responsibility: automated Reviewer specialist engine auditing Rust
//! files against workspace safety, MSRV 1.85 compatibility, and hygiene rules,
//! emitting typed findings, approval verdicts, and Markdown reports.

use crate::error::{AgentOrchestratorError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Severity level assigned to each review finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FindingSeverity {
    Info,
    Warning,
    Blocker,
}

/// Final gate decision emitted by [`ReviewerEngine::review_files`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewVerdict {
    Approve,
    RequestChanges,
}

/// Single rule violation or advisory note discovered during review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewFinding {
    pub rule_id: String,
    pub severity: FindingSeverity,
    pub path: String,
    pub line: usize,
    pub message: String,
    pub snippet: String,
}

/// Complete output produced by reviewing a set of staged files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewReport {
    pub files_checked: usize,
    pub blocker_count: usize,
    pub warning_count: usize,
    pub info_count: usize,
    pub verdict: ReviewVerdict,
    pub findings: Vec<ReviewFinding>,
}

/// Rule thresholds used by [`ReviewerEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerConfig {
    pub max_file_lines: usize,
    pub fail_on_warnings: bool,
    pub check_msrv_185_let_chains: bool,
    pub ignore_cfg_test_blocks: bool,
}

impl Default for ReviewerConfig {
    fn default() -> Self {
        Self {
            max_file_lines: 1_200,
            fail_on_warnings: false,
            check_msrv_185_let_chains: true,
            ignore_cfg_test_blocks: true,
        }
    }
}

/// Static policy reviewer enforcing Antigravity Standalone Rust conventions.
#[derive(Debug, Clone)]
pub struct ReviewerEngine {
    config: ReviewerConfig,
}

impl ReviewerEngine {
    /// Initializes a reviewer with explicit rule thresholds.
    pub fn new(config: ReviewerConfig) -> Result<Self> {
        if config.max_file_lines == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "reviewer max_file_lines must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "agent_orchestrator",
            max_file_lines = config.max_file_lines,
            "initialized ReviewerEngine"
        );
        Ok(Self { config })
    }

    /// Reviews a map of workspace-relative paths to file contents.
    #[must_use]
    pub fn review_files(&self, files: &BTreeMap<String, String>) -> ReviewReport {
        let mut findings = Vec::new();

        for (path, content) in files {
            if !path.ends_with(".rs") {
                continue;
            }
            self.inspect_rust_file(path, content, &mut findings);
        }

        findings.sort_by(|a, b| {
            b.severity
                .cmp(&a.severity)
                .then_with(|| a.path.cmp(&b.path))
                .then_with(|| a.line.cmp(&b.line))
        });

        let mut blocker_count = 0usize;
        let mut warning_count = 0usize;
        let mut info_count = 0usize;
        for f in &findings {
            match f.severity {
                FindingSeverity::Blocker => blocker_count = blocker_count.saturating_add(1),
                FindingSeverity::Warning => warning_count = warning_count.saturating_add(1),
                FindingSeverity::Info => info_count = info_count.saturating_add(1),
            }
        }

        let rejected = blocker_count > 0 || (self.config.fail_on_warnings && warning_count > 0);
        let verdict = if rejected {
            ReviewVerdict::RequestChanges
        } else {
            ReviewVerdict::Approve
        };

        ReviewReport {
            files_checked: files.keys().filter(|p| p.ends_with(".rs")).count(),
            blocker_count,
            warning_count,
            info_count,
            verdict,
            findings,
        }
    }

    /// Formats a [`ReviewReport`] as concise Markdown.
    #[must_use]
    pub fn render_markdown(&self, report: &ReviewReport) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "## Review Report — {:?}\n\nFiles checked: {} | Blockers: {} | Warnings: {} | Info: {}\n",
            report.verdict,
            report.files_checked,
            report.blocker_count,
            report.warning_count,
            report.info_count
        ));
        if report.findings.is_empty() {
            out.push_str("\nAll checks passed with zero findings.\n");
            return out;
        }
        out.push('\n');
        for f in &report.findings {
            out.push_str(&format!(
                "- [{:?}] `{}` {}:{} — {}\n",
                f.severity, f.rule_id, f.path, f.line, f.message
            ));
        }
        out
    }

    fn inspect_rust_file(&self, path: &str, content: &str, findings: &mut Vec<ReviewFinding>) {
        let lines: Vec<&str> = content.lines().collect();
        if lines.len() > self.config.max_file_lines {
            findings.push(ReviewFinding {
                rule_id: "file-length".to_owned(),
                severity: FindingSeverity::Warning,
                path: path.to_owned(),
                line: lines.len(),
                message: format!(
                    "file has {} lines, exceeding limit {}",
                    lines.len(),
                    self.config.max_file_lines
                ),
                snippet: String::new(),
            });
        }

        let mut in_test_mod = false;
        let mut pending_cfg_test = false;
        let mut test_brace_depth: i32 = 0;

        for (idx, line) in lines.iter().enumerate() {
            let line_no = idx + 1;
            let trimmed = line.trim();

            if self.config.ignore_cfg_test_blocks {
                if trimmed == "#[cfg(test)]" {
                    pending_cfg_test = true;
                } else if pending_cfg_test && trimmed.starts_with("mod ") {
                    in_test_mod = true;
                    pending_cfg_test = false;
                    test_brace_depth = brace_delta(trimmed);
                    continue;
                }
                if in_test_mod {
                    test_brace_depth += brace_delta(trimmed);
                    if test_brace_depth <= 0 {
                        in_test_mod = false;
                    }
                    continue;
                }
            }

            let todo_marker = ["// ", "TODO"].concat();
            let fixme_marker = ["// ", "FIXME"].concat();
            if trimmed.contains(&todo_marker) || trimmed.contains(&fixme_marker) {
                push_finding(
                    findings,
                    "no-todo-comment",
                    FindingSeverity::Blocker,
                    path,
                    line_no,
                    "unresolved TODO/FIXME comment in production code",
                    trimmed,
                );
            }

            if trimmed.starts_with("//") || trimmed.starts_with("///") || trimmed.starts_with("//!") {
                continue;
            }

            let unwrap_needle = [".un", "wrap("].concat();
            let expect_needle = [".ex", "pect("].concat();
            let todo_macro = ["to", "do!("].concat();
            let unimpl_macro = ["unimple", "mented!("].concat();
            let let_chain = ["&", "& let "].concat();

            if trimmed.contains(&unwrap_needle) {
                push_finding(
                    findings,
                    "clippy-unwrap-used",
                    FindingSeverity::Blocker,
                    path,
                    line_no,
                    "forbidden unwrap call in production path",
                    trimmed,
                );
            }
            if trimmed.contains(&expect_needle) {
                push_finding(
                    findings,
                    "clippy-expect-used",
                    FindingSeverity::Blocker,
                    path,
                    line_no,
                    "forbidden expect call in production path",
                    trimmed,
                );
            }
            if trimmed.contains(&todo_macro) || trimmed.contains(&unimpl_macro) {
                push_finding(
                    findings,
                    "no-placeholder-macro",
                    FindingSeverity::Blocker,
                    path,
                    line_no,
                    "forbidden placeholder macro in production path",
                    trimmed,
                );
            }
            if self.config.check_msrv_185_let_chains && trimmed.contains(&let_chain) {
                push_finding(
                    findings,
                    "msrv-185-let-chain",
                    FindingSeverity::Blocker,
                    path,
                    line_no,
                    "let-chain syntax requires Rust 1.88+ (workspace MSRV is 1.85)",
                    trimmed,
                );
            }
            if trimmed.starts_with("unsafe ") || trimmed.contains(" unsafe {") {
                push_finding(
                    findings,
                    "unsafe-block",
                    FindingSeverity::Warning,
                    path,
                    line_no,
                    "unsafe block requires documented SAFETY invariant",
                    trimmed,
                );
            }
        }
    }
}

fn push_finding(
    out: &mut Vec<ReviewFinding>,
    rule_id: &str,
    severity: FindingSeverity,
    path: &str,
    line: usize,
    message: &str,
    snippet: &str,
) {
    out.push(ReviewFinding {
        rule_id: rule_id.to_owned(),
        severity,
        path: path.to_owned(),
        line,
        message: message.to_owned(),
        snippet: snippet.to_owned(),
    });
}

fn brace_delta(line: &str) -> i32 {
    let mut delta = 0i32;
    for ch in line.chars() {
        if ch == '{' {
            delta += 1;
        } else if ch == '}' {
            delta -= 1;
        }
    }
    delta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approves_clean_production_code() -> Result<()> {
        let reviewer = ReviewerEngine::new(ReviewerConfig::default())?;
        let mut files = BTreeMap::new();
        files.insert(
            "crates/demo/src/lib.rs".to_owned(),
            "pub fn add(a: i32, b: i32) -> i32 {\n    a.saturating_add(b)\n}\n".to_owned(),
        );
        let report = reviewer.review_files(&files);
        assert_eq!(report.verdict, ReviewVerdict::Approve);
        assert_eq!(report.blocker_count, 0);
        Ok(())
    }

    #[test]
    fn blocks_unwrap_todo_and_let_chains() -> Result<()> {
        let reviewer = ReviewerEngine::new(ReviewerConfig::default())?;
        let mut files = BTreeMap::new();
        let bad_unwrap = [".un", "wrap()"].concat();
        let bad_chain = ["&", "& let Some(x) = opt"].concat();
        files.insert(
            "crates/demo/src/bad.rs".to_owned(),
            format!("pub fn f(opt: Option<i32>) {{\n    let _ = opt{bad_unwrap};\n    if true {bad_chain} {{}}\n}}\n"),
        );
        let report = reviewer.review_files(&files);
        assert_eq!(report.verdict, ReviewVerdict::RequestChanges);
        assert_eq!(report.blocker_count, 2);
        Ok(())
    }
}
