//! Module `editor_core::history::save_point`.
//!
//! Domain responsibility: tracking clean/dirty buffer status across transactional
//! undo, redo, branch switches, and disk flushes via monotonic transaction IDs.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Snapshot identifying the transaction state corresponding to the last disk save.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavePointMarker {
    pub saved_transaction_id: Option<u64>,
    pub saved_epoch_ms: u64,
    pub content_fingerprint: u64,
}

/// Dirty/clean status derived by comparing current undo tip against [`SavePointTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirtyState {
    Clean,
    Dirty,
    /// Save point fell off the retained undo history cap; treat as dirty until saved.
    SavePointEvicted,
}

/// Tracks save-point transaction IDs and disk flush acknowledgments for a buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavePointTracker {
    saved_tx: Option<u64>,
    saved_fingerprint: u64,
    current_tx: Option<u64>,
    current_fingerprint: u64,
    evicted: bool,
}

impl Default for SavePointTracker {
    fn default() -> Self {
        Self::new(0)
    }
}

impl SavePointTracker {
    /// Initializes a clean tracker matching an on-disk buffer content fingerprint.
    #[must_use]
    pub fn new(initial_fingerprint: u64) -> Self {
        Self {
            saved_tx: None,
            saved_fingerprint: initial_fingerprint,
            current_tx: None,
            current_fingerprint: initial_fingerprint,
            evicted: false,
        }
    }

    /// Updates the current transaction cursor after an edit, undo, or redo.
    pub fn observe_head(&mut self, current_tx: Option<u64>, content_fingerprint: u64) {
        self.current_tx = current_tx;
        self.current_fingerprint = content_fingerprint;
    }

    /// Marks the current buffer state as persisted on disk.
    pub fn mark_saved(
        &mut self,
        current_tx: Option<u64>,
        content_fingerprint: u64,
        saved_epoch_ms: u64,
    ) -> SavePointMarker {
        self.saved_tx = current_tx;
        self.saved_fingerprint = content_fingerprint;
        self.current_tx = current_tx;
        self.current_fingerprint = content_fingerprint;
        self.evicted = false;
        debug!(
            target: "editor_core",
            saved_tx = ?current_tx,
            "recorded buffer save point"
        );
        SavePointMarker {
            saved_transaction_id: current_tx,
            saved_epoch_ms,
            content_fingerprint,
        }
    }

    /// Notifies the tracker that undo compaction evicted transaction `evicted_tx_id`.
    pub fn notify_transaction_evicted(&mut self, evicted_tx_id: u64) {
        if self.saved_tx == Some(evicted_tx_id) {
            self.evicted = true;
        }
    }

    /// Evaluates whether the buffer currently matches the saved disk revision.
    #[must_use]
    pub fn dirty_state(&self) -> DirtyState {
        if self.current_fingerprint == self.saved_fingerprint && self.current_tx == self.saved_tx {
            return DirtyState::Clean;
        }
        if self.evicted {
            return DirtyState::SavePointEvicted;
        }
        DirtyState::Dirty
    }

    /// Returns `true` when the buffer differs from its saved baseline.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.dirty_state() != DirtyState::Clean
    }

    /// Verifies that closing the buffer without saving won't silently drop unsaved changes.
    pub fn ensure_clean_for_close(&self) -> Result<()> {
        if self.is_dirty() {
            return Err(EditorCoreError::InvalidState(
                "buffer has unsaved changes since last save point".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_clean_dirty_undo_to_savepoint_and_eviction() -> Result<()> {
        let mut tracker = SavePointTracker::new(0x1111);
        assert!(!tracker.is_dirty());

        tracker.observe_head(Some(1), 0x2222);
        assert_eq!(tracker.dirty_state(), DirtyState::Dirty);

        let _ = tracker.mark_saved(Some(1), 0x2222, 1000);
        tracker.ensure_clean_for_close()?;

        tracker.observe_head(Some(2), 0x3333);
        assert!(tracker.is_dirty());

        // Undo back to transaction 1 restores clean state.
        tracker.observe_head(Some(1), 0x2222);
        assert_eq!(tracker.dirty_state(), DirtyState::Clean);

        tracker.observe_head(Some(3), 0x4444);
        tracker.notify_transaction_evicted(1);
        assert_eq!(tracker.dirty_state(), DirtyState::SavePointEvicted);
        Ok(())
    }
}
