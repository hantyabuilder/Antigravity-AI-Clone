//! Module `editor_core::rope::validate`.
//!
//! Domain responsibility: structural and encoding invariant checkers for rope
//! leaf chunks, UTF-8 boundary alignment, line-ending normalization checks, and
//! summary verification under `cargo test` / debug assertions.

use serde::{Deserialize, Serialize};

use crate::rope::summary::TextSummary;

/// Kind of invariant violation detected while auditing rope chunks or summaries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RopeInvariantViolation {
    ChunkExceedsMaxBytes { len: usize, max_len: usize },
    EmptyInternalChunk { chunk_index: usize },
    InvalidUtf8Payload { chunk_index: usize, valid_up_to: usize },
    SummaryMismatch { expected_bytes: usize, actual_bytes: usize },
    LineCountMismatch { expected_lines: usize, actual_lines: usize },
}

/// Validates a raw byte buffer as UTF-8 and ensures it stays under `max_chunk_bytes`.
pub fn validate_utf8_chunk(
    chunk_index: usize,
    bytes: &[u8],
    max_chunk_bytes: usize,
    allow_empty: bool,
) -> Result<&str, RopeInvariantViolation> {
    if !allow_empty && bytes.is_empty() {
        return Err(RopeInvariantViolation::EmptyInternalChunk { chunk_index });
    }
    if bytes.len() > max_chunk_bytes {
        return Err(RopeInvariantViolation::ChunkExceedsMaxBytes {
            len: bytes.len(),
            max_len: max_chunk_bytes,
        });
    }
    match core::str::from_utf8(bytes) {
        Ok(text) => Ok(text),
        Err(err) => Err(RopeInvariantViolation::InvalidUtf8Payload {
            chunk_index,
            valid_up_to: err.valid_up_to(),
        }),
    }
}

/// Verifies that an aggregated [`TextSummary`] matches recomputing across all `chunks`.
pub fn validate_chunks_summary(
    chunks: &[&str],
    claimed: TextSummary,
    max_chunk_bytes: usize,
) -> Result<(), RopeInvariantViolation> {
    let mut recomputed = TextSummary::ZERO;
    let allow_empty = chunks.len() <= 1;

    for (idx, chunk) in chunks.iter().enumerate() {
        let validated = validate_utf8_chunk(idx, chunk.as_bytes(), max_chunk_bytes, allow_empty)?;
        recomputed += TextSummary::from_str(validated);
    }

    if recomputed.bytes != claimed.bytes {
        return Err(RopeInvariantViolation::SummaryMismatch {
            expected_bytes: recomputed.bytes,
            actual_bytes: claimed.bytes,
        });
    }

    if recomputed.lines != claimed.lines {
        return Err(RopeInvariantViolation::LineCountMismatch {
            expected_lines: recomputed.lines,
            actual_lines: claimed.lines,
        });
    }

    Ok(())
}

/// Returns `true` when `text` contains only `\n` line endings (no stray `\r`).
#[must_use]
pub fn has_normalized_lf_endings(text: &str) -> bool {
    !text.as_bytes().contains(&b'\r')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_chunk_boundaries_and_summaries() {
        let chunks = ["hello\n", "world!"];
        let summary = TextSummary::from_str(chunks[0]) + TextSummary::from_str(chunks[1]);
        assert!(validate_chunks_summary(&chunks, summary, 64).is_ok());

        let broken = TextSummary {
            bytes: 999,
            ..summary
        };
        assert!(matches!(
            validate_chunks_summary(&chunks, broken, 64),
            Err(RopeInvariantViolation::SummaryMismatch { .. })
        ));
    }

    #[test]
    fn rejects_invalid_utf8_and_cr_endings() {
        let bad_utf8 = [0xff_u8, 0xfe_u8];
        assert!(matches!(
            validate_utf8_chunk(0, &bad_utf8, 64, false),
            Err(RopeInvariantViolation::InvalidUtf8Payload { .. })
        ));
        assert!(has_normalized_lf_endings("a\nb\n"));
        assert!(!has_normalized_lf_endings("a\r\nb"));
    }
}
