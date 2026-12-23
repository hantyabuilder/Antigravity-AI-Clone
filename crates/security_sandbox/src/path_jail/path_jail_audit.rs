//! Module `security_sandbox::path_jail::path_jail_audit`.
//!
//! Domain responsibility: bounded append-only audit trail recording every workspace
//! path-jail decision (`Allowed` vs `Denied`) with normalized paths and failure
//! causes for security review and deterministic trace telemetry.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

use crate::error::{Result, SecuritySandboxError};
use crate::path_jail::path_jail_config::JailAccessMode;

/// Enforcement verdict recorded in the path-jail audit log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JailAuditVerdict {
    Allowed,
    DeniedEscape,
    DeniedProtectedSubpath,
    DeniedBlockedExtension,
    DeniedInvalidCharacters,
}

/// Single immutable path-jail enforcement event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JailAuditRecord {
    pub sequence: u64,
    pub timestamp_ms: u64,
    pub actor_id: String,
    pub requested_path: String,
    pub normalized_relative: Option<String>,
    pub mode: JailAccessMode,
    pub verdict: JailAuditVerdict,
    pub detail: String,
}

/// Bounded ring-buffer audit log capturing workspace filesystem boundary checks.
#[derive(Debug, Clone)]
pub struct PathJailAuditLog {
    max_entries: usize,
    next_seq: u64,
    records: VecDeque<JailAuditRecord>,
    total_denied: u64,
}

impl Default for PathJailAuditLog {
    fn default() -> Self {
        Self {
            max_entries: 1_024,
            next_seq: 1,
            records: VecDeque::new(),
            total_denied: 0,
        }
    }
}

impl PathJailAuditLog {
    /// Creates an audit log retaining up to `max_entries` recent records.
    pub fn new(max_entries: usize) -> Result<Self> {
        if max_entries == 0 {
            return Err(SecuritySandboxError::InvalidState(
                "path-jail audit max_entries must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            max_entries,
            next_seq: 1,
            records: VecDeque::with_capacity(max_entries.min(64)),
            total_denied: 0,
        })
    }

    /// Appends a path-jail decision and returns the assigned monotonic sequence ID.
    pub fn record(
        &mut self,
        timestamp_ms: u64,
        actor_id: impl Into<String>,
        requested_path: impl Into<String>,
        normalized_relative: Option<String>,
        mode: JailAccessMode,
        verdict: JailAuditVerdict,
        detail: impl Into<String>,
    ) -> u64 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let req = requested_path.into();
        let det = detail.into();

        if verdict != JailAuditVerdict::Allowed {
            self.total_denied = self.total_denied.saturating_add(1);
            warn!(
                target: "security_sandbox",
                seq,
                verdict = ?verdict,
                path = %req,
                "path jail blocked filesystem access"
            );
        } else {
            debug!(target: "security_sandbox", seq, path = %req, "path jail allowed access");
        }

        if self.records.len() >= self.max_entries {
            self.records.pop_front();
        }
        self.records.push_back(JailAuditRecord {
            sequence: seq,
            timestamp_ms,
            actor_id: actor_id.into(),
            requested_path: req,
            normalized_relative,
            mode,
            verdict,
            detail: det,
        });
        seq
    }

    /// Returns all retained denial records in chronological order.
    #[must_use]
    pub fn denied_records(&self) -> Vec<&JailAuditRecord> {
        self.records
            .iter()
            .filter(|r| r.verdict != JailAuditVerdict::Allowed)
            .collect()
    }

    /// Total denials observed over the lifetime of this audit log.
    #[must_use]
    pub const fn total_denied(&self) -> u64 {
        self.total_denied
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_allowed_and_denied_jail_audits_with_bounded_ring() -> Result<()> {
        let mut log = PathJailAuditLog::new(2)?;
        let _ = log.record(
            100,
            "coder-1",
            "src/lib.rs",
            Some("src/lib.rs".to_owned()),
            JailAccessMode::ReadWrite,
            JailAuditVerdict::Allowed,
            "inside workspace",
        );
        let _ = log.record(
            110,
            "coder-1",
            "../../etc/passwd",
            None,
            JailAccessMode::ReadOnly,
            JailAuditVerdict::DeniedEscape,
            "parent traversal above workspace root",
        );
        assert_eq!(log.total_denied(), 1);
        assert_eq!(log.denied_records().len(), 1);
        Ok(())
    }
}
