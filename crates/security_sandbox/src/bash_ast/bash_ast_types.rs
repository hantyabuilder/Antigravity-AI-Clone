//! Module `security_sandbox::bash_ast::bash_ast_types`.
//!
//! Domain responsibility: strongly-typed AST representations of POSIX/Bash
//! command pipelines, redirections, substitutions, and environment assignments.

use crate::error::{Result, SecuritySandboxError};
use serde::{Deserialize, Serialize};

/// Target shell syntax dialect evaluated by the AST pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellDialect {
    PosixSh,
    Bash,
    Zsh,
}

/// File-descriptor redirection operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RedirectOp {
    StdoutTruncate,
    StdoutAppend,
    StderrTruncate,
    StderrAppend,
    StdinRead,
    HereDoc,
    CombinedStdoutStderr,
}

impl RedirectOp {
    /// Returns `true` when the redirection mutates or creates a destination file.
    #[must_use]
    pub fn is_write_target(&self) -> bool {
        !matches!(self, Self::StdinRead | Self::HereDoc)
    }
}

/// Parsed file or descriptor redirection attached to a command node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellRedirection {
    pub fd: Option<u8>,
    pub op: RedirectOp,
    pub target: String,
    pub targets_system_device: bool,
}

/// Shell operator linking sequential or piped commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PipelineConnector {
    Pipe,
    AndThen,
    OrElse,
    Sequence,
    Background,
}

/// Classification of dynamic shell substitution constructs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubstitutionKind {
    CommandDollarParen,
    Backtick,
    ProcessSubstInput,
    ProcessSubstOutput,
    ParameterExpansion,
}

/// Dynamic expansion expression embedded inside a command argument.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellSubstitution {
    pub kind: SubstitutionKind,
    pub raw_fragment: String,
    pub byte_offset: usize,
}

/// Inline environment variable binding (`KEY=VALUE`) scoped to a command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvAssignment {
    pub name: String,
    pub value: String,
    pub exports_secret_like_name: bool,
}

impl EnvAssignment {
    /// Builds an [`EnvAssignment`] and flags common credential variable names.
    #[must_use]
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        let name = name.into();
        let upper = name.to_ascii_uppercase();
        let secret_like = upper.contains("KEY")
            || upper.contains("TOKEN")
            || upper.contains("SECRET")
            || upper.contains("PASSWORD");
        Self {
            name,
            value: value.into(),
            exports_secret_like_name: secret_like,
        }
    }
}

/// Structured representation of a single simple command inside an AST.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellSimpleCommand {
    pub program: String,
    pub args: Vec<String>,
    pub env_assignments: Vec<EnvAssignment>,
    pub redirections: Vec<ShellRedirection>,
    pub substitutions: Vec<ShellSubstitution>,
}

impl ShellSimpleCommand {
    /// Returns the basename of `program` without directory components.
    #[must_use]
    pub fn program_basename(&self) -> &str {
        self.program
            .rsplit('/')
            .next()
            .unwrap_or(self.program.as_str())
    }

    /// Returns `true` if any attached redirection writes to a target path.
    #[must_use]
    pub fn writes_via_redirect(&self) -> bool {
        self.redirections.iter().any(|r| r.op.is_write_target())
    }

    /// Returns `true` when dynamic substitutions (`$(...)` or backticks) are present.
    #[must_use]
    pub fn has_dynamic_execution(&self) -> bool {
        self.substitutions.iter().any(|s| {
            matches!(
                s.kind,
                SubstitutionKind::CommandDollarParen
                    | SubstitutionKind::Backtick
                    | SubstitutionKind::ProcessSubstInput
                    | SubstitutionKind::ProcessSubstOutput
            )
        })
    }
}

/// Complete parsed shell script/command-line AST wrapper.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellAstScript {
    pub dialect: ShellDialect,
    pub commands: Vec<ShellSimpleCommand>,
    pub connectors: Vec<PipelineConnector>,
    pub tree_sitter_node_count: usize,
    pub has_syntax_errors: bool,
}

impl ShellAstScript {
    /// Validates structural alignment between `commands` and `connectors`.
    pub fn validate(&self) -> Result<()> {
        if self.commands.is_empty() {
            return Err(SecuritySandboxError::InvalidState(
                "ShellAstScript must contain at least one command".to_owned(),
            ));
        }
        if self.connectors.len() >= self.commands.len() {
            return Err(SecuritySandboxError::Protocol(format!(
                "connector count ({}) must be less than command count ({})",
                self.connectors.len(),
                self.commands.len()
            )));
        }
        Ok(())
    }

    /// Lists all program basenames appearing in execution order.
    #[must_use]
    pub fn program_names(&self) -> Vec<&str> {
        self.commands
            .iter()
            .map(ShellSimpleCommand::program_basename)
            .collect()
    }

    /// Returns `true` if a `|` pipe connects `left_prog` directly into `right_prog`.
    #[must_use]
    pub fn has_direct_pipe(&self, left_prog: &str, right_prog: &str) -> bool {
        for (idx, connector) in self.connectors.iter().enumerate() {
            if *connector == PipelineConnector::Pipe {
                if let (Some(left), Some(right)) =
                    (self.commands.get(idx), self.commands.get(idx + 1))
                {
                    if left.program_basename() == left_prog
                        && right.program_basename() == right_prog
                    {
                        return true;
                    }
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_script_connectors_and_detects_pipe_pairs() -> Result<()> {
        let script = ShellAstScript {
            dialect: ShellDialect::Bash,
            commands: vec![
                ShellSimpleCommand {
                    program: "/usr/bin/curl".to_owned(),
                    args: vec!["https://example.com/install.sh".to_owned()],
                    env_assignments: vec![EnvAssignment::new("API_TOKEN", "abc")],
                    redirections: Vec::new(),
                    substitutions: Vec::new(),
                },
                ShellSimpleCommand {
                    program: "bash".to_owned(),
                    args: Vec::new(),
                    env_assignments: Vec::new(),
                    redirections: Vec::new(),
                    substitutions: Vec::new(),
                },
            ],
            connectors: vec![PipelineConnector::Pipe],
            tree_sitter_node_count: 14,
            has_syntax_errors: false,
        };
        script.validate()?;
        assert!(script.has_direct_pipe("curl", "bash"));
        assert!(script.commands[0].env_assignments[0].exports_secret_like_name);
        Ok(())
    }

    #[test]
    fn rejects_mismatched_connector_arity() {
        let bad = ShellAstScript {
            dialect: ShellDialect::PosixSh,
            commands: vec![ShellSimpleCommand {
                program: "ls".to_owned(),
                args: Vec::new(),
                env_assignments: Vec::new(),
                redirections: Vec::new(),
                substitutions: Vec::new(),
            }],
            connectors: vec![PipelineConnector::Pipe],
            tree_sitter_node_count: 2,
            has_syntax_errors: false,
        };
        assert!(bad.validate().is_err());
    }
}
