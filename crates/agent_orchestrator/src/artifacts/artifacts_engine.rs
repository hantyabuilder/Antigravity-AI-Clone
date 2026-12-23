//! Structured plan, diff walkthrough, and verification report artifact generator.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{AgentOrchestratorError, Result};

/// Semantic category assigned to an emitted agent artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactKind {
    ImplementationPlan,
    TaskChecklist,
    DiffWalkthrough,
    VerificationReport,
}

impl ArtifactKind {
    /// Stable lowercase identifier serialized inside Markdown frontmatter.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ImplementationPlan => "implementation_plan",
            Self::TaskChecklist => "task_checklist",
            Self::DiffWalkthrough => "diff_walkthrough",
            Self::VerificationReport => "verification_report",
        }
    }
}

/// Ordered section appended into an artifact document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactSection {
    pub heading: String,
    pub body: String,
}

/// Versioned, checksummed artifact ready for persistence or UI inspection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactRecord {
    pub id: String,
    pub kind: ArtifactKind,
    pub title: String,
    pub revision: u32,
    pub checksum_fnv64: u64,
    pub sections: Vec<ArtifactSection>,
    pub rendered_markdown: String,
}

/// Synthesizes deterministic Markdown artifacts and bumps revisions only on content changes.
#[derive(Debug, Default, Clone)]
pub struct ArtifactsEngine {
    records: BTreeMap<String, ArtifactRecord>,
}

impl ArtifactsEngine {
    /// Creates an empty artifact registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Renders and stores an artifact, bumping `revision` only when its FNV-1a checksum changes.
    pub fn publish(
        &mut self,
        id: &str,
        kind: ArtifactKind,
        title: &str,
        sections: Vec<ArtifactSection>,
    ) -> Result<&ArtifactRecord> {
        if id.trim().is_empty() || title.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "artifact id and title cannot be empty".to_owned(),
            ));
        }

        let body_md = render_sections(&sections);
        let checksum = fnv1a_64(body_md.as_bytes());
        let next_revision = match self.records.get(id) {
            Some(prev) if prev.checksum_fnv64 == checksum && prev.title == title => prev.revision,
            Some(prev) => prev.revision.saturating_add(1),
            None => 1,
        };

        let mut rendered = String::with_capacity(body_md.len().saturating_add(160));
        let _ = writeln!(rendered, "---");
        let _ = writeln!(rendered, "id: {id}");
        let _ = writeln!(rendered, "kind: {}", kind.as_str());
        let _ = writeln!(rendered, "title: \"{title}\"");
        let _ = writeln!(rendered, "revision: {next_revision}");
        let _ = writeln!(rendered, "checksum: {checksum:016x}");
        let _ = writeln!(rendered, "---\n");
        let _ = writeln!(rendered, "# {title}\n");
        rendered.push_str(&body_md);

        let record = ArtifactRecord {
            id: id.to_owned(),
            kind,
            title: title.to_owned(),
            revision: next_revision,
            checksum_fnv64: checksum,
            sections,
            rendered_markdown: rendered,
        };
        debug!(
            target: "agent_orchestrator",
            id,
            revision = next_revision,
            "published structured artifact"
        );
        self.records.insert(id.to_owned(), record);
        self.records.get(id).ok_or_else(|| {
            AgentOrchestratorError::InvalidState("inserted artifact missing from map".to_owned())
        })
    }

    /// Retrieves a stored artifact by ID.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&ArtifactRecord> {
        self.records.get(id)
    }

    /// Returns all stored artifacts ordered deterministically by ID.
    #[must_use]
    pub fn list(&self) -> Vec<&ArtifactRecord> {
        self.records.values().collect()
    }
}

fn render_sections(sections: &[ArtifactSection]) -> String {
    let mut out = String::new();
    for section in sections {
        let _ = writeln!(out, "## {}\n", section.heading.trim());
        out.push_str(section.body.trim_end());
        out.push_str("\n\n");
    }
    out
}

/// Deterministic 64-bit FNV-1a checksum avoiding external hashing dependencies.
fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bumps_revision_only_when_content_changes() -> Result<()> {
        let mut engine = ArtifactsEngine::new();
        let sections = vec![ArtifactSection {
            heading: "Goal".to_owned(),
            body: "Add Slice 13 components.".to_owned(),
        }];

        let rev1 = engine
            .publish("plan-13", ArtifactKind::ImplementationPlan, "Slice 13 Plan", sections.clone())?
            .revision;
        assert_eq!(rev1, 1);

        let same = engine
            .publish("plan-13", ArtifactKind::ImplementationPlan, "Slice 13 Plan", sections)?
            .revision;
        assert_eq!(same, 1);

        let updated = engine
            .publish(
                "plan-13",
                ArtifactKind::ImplementationPlan,
                "Slice 13 Plan",
                vec![ArtifactSection {
                    heading: "Goal".to_owned(),
                    body: "Add Slice 13 components and verify.".to_owned(),
                }],
            )?
            .rendered_markdown
            .clone();
        assert_eq!(engine.get("plan-13").map(|r| r.revision), Some(2));
        assert!(updated.contains("revision: 2"));
        assert!(updated.contains("## Goal"));
        Ok(())
    }
}
