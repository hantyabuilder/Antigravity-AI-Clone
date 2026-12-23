//! Bounded CDP screencast QA frame recorder with idle duplicate-frame deduplication.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{BrowserSubagentError, Result};

/// Encoded image format emitted by CDP `Page.startScreencast`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameFormat {
    WebP,
    Png,
    Jpeg,
}

/// Memory and retention limits bounding long-running browser QA recordings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastConfig {
    pub format: FrameFormat,
    pub max_frames: usize,
    pub max_total_bytes: usize,
    pub deduplicate_identical: bool,
}

impl Default for ScreencastConfig {
    fn default() -> Self {
        Self {
            format: FrameFormat::WebP,
            max_frames: 600,
            max_total_bytes: 64 * 1024 * 1024,
            deduplicate_identical: true,
        }
    }
}

/// Single captured screencast frame with dimensions and content checksum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastFrame {
    pub sequence: u64,
    pub timestamp_ms: u64,
    pub width: u32,
    pub height: u32,
    pub format: FrameFormat,
    pub checksum_fnv64: u64,
    pub bytes: Vec<u8>,
}

/// Summary metrics describing a completed browser QA recording session.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RecordingSummary {
    pub retained_frames: usize,
    pub dropped_duplicates: usize,
    pub evicted_frames: usize,
    pub total_bytes: usize,
    pub duration_ms: u64,
}

/// Ring-buffered screencast frame store used by the browser sub-agent QA pipeline.
#[derive(Debug, Clone)]
pub struct ScreencastEngine {
    config: ScreencastConfig,
    frames: VecDeque<ScreencastFrame>,
    total_bytes: usize,
    last_checksum: Option<u64>,
    next_sequence: u64,
    dropped_duplicates: usize,
    evicted_frames: usize,
}

impl ScreencastEngine {
    /// Validates recording limits and creates a new [`ScreencastEngine`].
    pub fn new(config: ScreencastConfig) -> Result<Self> {
        if config.max_frames == 0 || config.max_total_bytes == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "screencast max_frames and max_total_bytes must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            config,
            frames: VecDeque::new(),
            total_bytes: 0,
            last_checksum: None,
            next_sequence: 1,
            dropped_duplicates: 0,
            evicted_frames: 0,
        })
    }

    /// Appends a captured frame, optionally skipping consecutive identical frames.
    ///
    /// Returns `Ok(true)` if retained, or `Ok(false)` if deduplicated.
    pub fn push_frame(
        &mut self,
        timestamp_ms: u64,
        width: u32,
        height: u32,
        bytes: Vec<u8>,
    ) -> Result<bool> {
        if bytes.is_empty() {
            return Err(BrowserSubagentError::InvalidState(
                "screencast frame payload cannot be empty".to_owned(),
            ));
        }
        if bytes.len() > self.config.max_total_bytes {
            return Err(BrowserSubagentError::InvalidState(format!(
                "single frame ({} bytes) exceeds recording budget ({} bytes)",
                bytes.len(),
                self.config.max_total_bytes
            )));
        }

        let checksum = fnv1a_64(&bytes);
        if self.config.deduplicate_identical && self.last_checksum == Some(checksum) {
            self.dropped_duplicates = self.dropped_duplicates.saturating_add(1);
            return Ok(false);
        }

        let seq = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        let len = bytes.len();
        self.frames.push_back(ScreencastFrame {
            sequence: seq,
            timestamp_ms,
            width,
            height,
            format: self.config.format,
            checksum_fnv64: checksum,
            bytes,
        });
        self.total_bytes = self.total_bytes.saturating_add(len);
        self.last_checksum = Some(checksum);
        self.evict_to_budget();

        debug!(
            target: "browser_subagent",
            seq,
            retained = self.frames.len(),
            total_bytes = self.total_bytes,
            "recorded screencast frame"
        );
        Ok(true)
    }

    /// Returns a summary of retained, duplicated, and evicted frames.
    #[must_use]
    pub fn summary(&self) -> RecordingSummary {
        let duration_ms = match (self.frames.front(), self.frames.back()) {
            (Some(first), Some(last)) => last.timestamp_ms.saturating_sub(first.timestamp_ms),
            _ => 0,
        };
        RecordingSummary {
            retained_frames: self.frames.len(),
            dropped_duplicates: self.dropped_duplicates,
            evicted_frames: self.evicted_frames,
            total_bytes: self.total_bytes,
            duration_ms,
        }
    }

    /// Returns retained frames in chronological order.
    #[must_use]
    pub fn frames(&self) -> &VecDeque<ScreencastFrame> {
        &self.frames
    }

    fn evict_to_budget(&mut self) {
        while self.frames.len() > self.config.max_frames
            || (self.total_bytes > self.config.max_total_bytes && self.frames.len() > 1)
        {
            if let Some(evicted) = self.frames.pop_front() {
                self.total_bytes = self.total_bytes.saturating_sub(evicted.bytes.len());
                self.evicted_frames = self.evicted_frames.saturating_add(1);
            } else {
                break;
            }
        }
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
    fn deduplicates_idle_frames_and_evicts_to_memory_budget() -> Result<()> {
        let mut rec = ScreencastEngine::new(ScreencastConfig {
            format: FrameFormat::WebP,
            max_frames: 2,
            max_total_bytes: 20,
            deduplicate_identical: true,
        })?;

        assert!(rec.push_frame(100, 1280, 720, vec![1, 2, 3, 4])?);
        assert!(!rec.push_frame(150, 1280, 720, vec![1, 2, 3, 4])?);
        assert!(rec.push_frame(200, 1280, 720, vec![5, 6, 7, 8])?);
        assert!(rec.push_frame(350, 1280, 720, vec![9, 10, 11, 12])?);

        let sum = rec.summary();
        assert_eq!(sum.retained_frames, 2);
        assert_eq!(sum.dropped_duplicates, 1);
        assert_eq!(sum.evicted_frames, 1);
        assert_eq!(sum.duration_ms, 150);
        Ok(())
    }
}
