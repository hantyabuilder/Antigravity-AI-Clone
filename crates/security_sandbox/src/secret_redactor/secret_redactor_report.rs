//! Module `security_sandbox::secret_redactor::secret_redactor_report`.
//!
//! Domain responsibility: constructing safe, zero-leak telemetry summaries of
//! redacted credentials (matched pattern counts, byte spans, source channel)
//! suitable for Mission Control badges and trace archives without ever exposing raw tokens.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{Result, SecuritySandboxError};
use crate::secret_redactor::secret_redactor_patterns::SecretPatternMatch;

/// Origin channel scanned by `secret_redactor` before LLM or disk egress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RedactedChannel {
    LlmPrompt,
    ToolOutput,
    TerminalPty,
    TraceArchive,
    EnvironmentExport,
}

/// Safe finding metadata omitting raw credential text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactedFindingMeta {
    pub rule_label: String,
    pub byte_start: usize,
    pub byte_len: usize,
}

/// Aggregated redaction report emitted after scrubbing an outbound payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretRedactionReport {
    pub channel: RedactedChannel,
    pub scanned_bytes: usize,
    pub total_redactions: usize,
    pub counts_by_rule: BTreeMap<String, usize>,
    pub findings: Vec<RedactedFindingMeta>,
}

impl SecretRedactionReport {
    /// Builds a clean zero-leak report from a slice of [`SecretPatternMatch`] findings.
    pub fn from_pattern_matches(
        channel: RedactedChannel,
        scanned_bytes: usize,
        matches: &[SecretPatternMatch],
    ) -> Result<Self> {
        let mut counts_by_rule = BTreeMap::new();
        let mut findings = Vec::with_capacity(matches.len());

        for m in matches {
            if m.end < m.start || m.end > scanned_bytes {
                return Err(SecuritySandboxError::InvalidState(format!(
                    "secret match span {}..{} out of bounds for scanned_bytes {}",
                    m.start, m.end, scanned_bytes
                )));
            }
            let label = format!("{:?}", m.kind);
            *counts_by_rule.entry(label.clone()).or_insert(0) += 1;
            findings.push(RedactedFindingMeta {
                rule_label: label,
                byte_start: m.start,
                byte_len: m.end.saturating_sub(m.start),
            });
        }

        debug!(
            target: "security_sandbox",
            channel = ?channel,
            redactions = findings.len(),
            "generated safe secret redaction report"
        );
        Ok(Self {
            channel,
            scanned_bytes,
            total_redactions: findings.len(),
            counts_by_rule,
            findings,
        })
    }

    /// Returns `true` when zero secrets were detected in the scanned payload.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.total_redactions == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secret_redactor::secret_redactor_patterns::SecretPatternKind;

    #[test]
    fn summarizes_redactions_without_retaining_secret_values() -> Result<()> {
        let matches = vec![
            SecretPatternMatch {
                kind: SecretPatternKind::OpenAiKey,
                start: 10,
                end: 42,
            },
            SecretPatternMatch {
                kind: SecretPatternKind::GitHubToken,
                start: 50,
                end: 90,
            },
        ];
        let report = SecretRedactionReport::from_pattern_matches(
            RedactedChannel::LlmPrompt,
            120,
            &matches,
        )?;
        assert!(!report.is_clean());
        assert_eq!(report.total_redactions, 2);
        assert_eq!(report.counts_by_rule.get("OpenAiKey"), Some(&1));
        Ok(())
    }
}
