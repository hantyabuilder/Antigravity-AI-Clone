//! Incremental workspace file indexing planner powered by content-addressed fingerprints.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use tracing::debug;

const DEFAULT_IGNORED_SEGMENTS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    ".next",
    "__pycache__",
    ".venv",
];

/// Content-addressed fingerprint stored per indexed workspace file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileFingerprint {
    pub size_bytes: u64,
    pub mtime_ms: u64,
    pub content_hash_fnv64: u64,
}

impl FileFingerprint {
    /// Computes a deterministic fingerprint from file contents and filesystem metadata.
    #[must_use]
    pub fn from_bytes(bytes: &[u8], mtime_ms: u64) -> Self {
        Self {
            size_bytes: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            mtime_ms,
            content_hash_fnv64: fnv1a_64(bytes),
        }
    }
}

/// Planned incremental indexing delta emitted after scanning workspace files.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexPlan {
    pub to_index: Vec<String>,
    pub unchanged: usize,
    pub ignored: usize,
    pub to_remove: Vec<String>,
}

/// Tracks indexed file fingerprints to skip unchanged or generated paths cleanly.
#[derive(Debug, Clone)]
pub struct IndexingEngine {
    ignored_segments: Vec<String>,
    fingerprints: BTreeMap<String, FileFingerprint>,
}

impl Default for IndexingEngine {
    fn default() -> Self {
        Self {
            ignored_segments: DEFAULT_IGNORED_SEGMENTS
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            fingerprints: BTreeMap::new(),
        }
    }
}

impl IndexingEngine {
    /// Creates an incremental indexer initialized with default ignore rules.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a custom directory/segment name to ignore during workspace scans.
    pub fn add_ignored_segment(&mut self, segment: impl Into<String>) {
        self.ignored_segments.push(segment.into());
    }

    /// Returns `true` when any path component matches a configured ignore rule.
    #[must_use]
    pub fn is_ignored(&self, rel_path: &str) -> bool {
        rel_path
            .split(['/', '\\'])
            .any(|part| self.ignored_segments.iter().any(|ign| ign == part))
    }

    /// Computes which files must be re-indexed, skipped, ignored, or evicted.
    #[must_use]
    pub fn plan_delta(&self, scanned: &BTreeMap<String, FileFingerprint>) -> IndexPlan {
        let mut plan = IndexPlan::default();
        let mut live_paths = BTreeSet::new();

        for (path, fp) in scanned {
            if self.is_ignored(path) {
                plan.ignored = plan.ignored.saturating_add(1);
                continue;
            }
            live_paths.insert(path.as_str());
            match self.fingerprints.get(path) {
                Some(prev)
                    if prev.content_hash_fnv64 == fp.content_hash_fnv64
                        && prev.size_bytes == fp.size_bytes =>
                {
                    plan.unchanged = plan.unchanged.saturating_add(1);
                }
                _ => {
                    plan.to_index.push(path.clone());
                }
            }
        }

        for existing_path in self.fingerprints.keys() {
            if !live_paths.contains(existing_path.as_str()) {
                plan.to_remove.push(existing_path.clone());
            }
        }

        debug!(
            target: "codebase_intelligence",
            to_index = plan.to_index.len(),
            unchanged = plan.unchanged,
            ignored = plan.ignored,
            to_remove = plan.to_remove.len(),
            "planned incremental workspace index delta"
        );
        plan
    }

    /// Records updated fingerprints after indexing completes and drops removed entries.
    pub fn commit_delta(
        &mut self,
        indexed: impl IntoIterator<Item = (String, FileFingerprint)>,
        removed: impl IntoIterator<Item = String>,
    ) {
        for path in removed {
            self.fingerprints.remove(&path);
        }
        for (path, fp) in indexed {
            self.fingerprints.insert(path, fp);
        }
    }

    /// Number of currently tracked workspace files.
    #[must_use]
    pub fn tracked_count(&self) -> usize {
        self.fingerprints.len()
    }
}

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
    fn skips_unchanged_and_ignored_files_and_detects_deletions() {
        let mut engine = IndexingEngine::new();
        let fp_a = FileFingerprint::from_bytes(b"fn a() {}", 100);
        let fp_b = FileFingerprint::from_bytes(b"fn b() {}", 100);
        engine.commit_delta(
            [
                ("src/a.rs".to_owned(), fp_a),
                ("src/b.rs".to_owned(), fp_b),
            ],
            [],
        );

        let mut scanned = BTreeMap::new();
        scanned.insert("src/a.rs".to_owned(), FileFingerprint::from_bytes(b"fn a() {}", 250));
        scanned.insert("src/c.rs".to_owned(), FileFingerprint::from_bytes(b"fn c() {}", 250));
        scanned.insert("target/debug/app".to_owned(), FileFingerprint::from_bytes(b"bin", 250));

        let plan = engine.plan_delta(&scanned);
        assert_eq!(plan.unchanged, 1);
        assert_eq!(plan.ignored, 1);
        assert_eq!(plan.to_index, vec!["src/c.rs".to_owned()]);
        assert_eq!(plan.to_remove, vec!["src/b.rs".to_owned()]);
    }
}
