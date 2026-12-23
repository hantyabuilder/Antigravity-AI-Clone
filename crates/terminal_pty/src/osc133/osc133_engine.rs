//! Module `terminal_pty::osc133::osc133_engine`.
//!
//! Domain responsibility: bounded shell-integration engine wrapping
//! [`Osc133Parser`] with stream capacity guards, retention eviction, per-block
//! timing/outcome metadata, and structured agent command-block queries.

use tracing::debug;

use crate::error::{Result, TerminalPtyError};

use super::osc133_parser::{CommandBlock, Osc133Marker, Osc133Parser};
use super::osc133_types::{
    CommandBlockMetadata, CommandOutcome, Osc133StreamLimits, ShellDialect,
};

/// Result emitted after feeding a PTY output chunk into [`Osc133Engine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Osc133FeedOutput {
    pub display_text: String,
    pub markers: Vec<Osc133Marker>,
    pub dropped_old_blocks: usize,
}

/// Bounded shell-integration coordinator tracking rich command-block metadata.
#[derive(Debug)]
pub struct Osc133Engine {
    parser: Osc133Parser,
    limits: Osc133StreamLimits,
    dialect: ShellDialect,
    current_cwd: Option<String>,
    active_started_at_ms: Option<u64>,
    metadata_by_id: Vec<CommandBlockMetadata>,
    processed_completed_count: usize,
}

impl Osc133Engine {
    /// Creates an OSC 133 engine after validating buffer and retention limits.
    pub fn new(dialect: ShellDialect, limits: Osc133StreamLimits) -> Result<Self> {
        limits.validate()?;
        Ok(Self {
            parser: Osc133Parser::new(),
            limits,
            dialect,
            current_cwd: None,
            active_started_at_ms: None,
            metadata_by_id: Vec::new(),
            processed_completed_count: 0,
        })
    }

    /// Updates tracked shell working directory (e.g., from OSC 7).
    pub fn set_cwd(&mut self, cwd: impl Into<String>) {
        self.current_cwd = Some(cwd.into());
    }

    /// Feeds raw PTY bytes at timestamp `now_ms`, extracting clean display text and markers.
    pub fn process_bytes(&mut self, bytes: &[u8], now_ms: u64) -> Result<Osc133FeedOutput> {
        if bytes.len() > self.limits.max_pending_bytes {
            return Err(TerminalPtyError::InvalidState(format!(
                "PTY chunk size {} exceeds max_pending_bytes {}",
                bytes.len(),
                self.limits.max_pending_bytes
            )));
        }
        let (display_text, markers) = self.parser.feed(bytes);
        for marker in &markers {
            if matches!(marker, Osc133Marker::OutputStart) {
                self.active_started_at_ms = Some(now_ms);
            }
        }

        let completed = self.parser.completed_blocks();
        while self.processed_completed_count < completed.len() {
            let block = &completed[self.processed_completed_count];
            let started = self.active_started_at_ms.unwrap_or(now_ms);
            let truncated = block.output.len() > self.limits.max_output_bytes_per_block;
            let meta = CommandBlockMetadata {
                block_id: block.block_id,
                shell: self.dialect,
                cwd: self.current_cwd.clone(),
                started_at_ms: started,
                finished_at_ms: Some(now_ms),
                output_bytes: block.output.len(),
                output_lines: block.output.lines().count(),
                outcome: CommandOutcome::from_exit_code(block.exit_code),
                truncated,
                properties: Vec::new(),
            };
            self.metadata_by_id.push(meta);
            self.processed_completed_count += 1;
            self.active_started_at_ms = None;
        }

        let mut dropped_old_blocks = 0usize;
        if self.metadata_by_id.len() > self.limits.max_retained_blocks {
            dropped_old_blocks = self.metadata_by_id.len() - self.limits.max_retained_blocks;
            self.metadata_by_id.drain(..dropped_old_blocks);
        }

        debug!(
            target: "terminal_pty",
            markers = markers.len(),
            retained_meta = self.metadata_by_id.len(),
            "processed PTY stream via Osc133Engine"
        );
        Ok(Osc133FeedOutput {
            display_text,
            markers,
            dropped_old_blocks,
        })
    }

    /// Returns true while a shell command is currently executing between `133;C` and `133;D`.
    #[must_use]
    pub fn is_command_running(&self) -> bool {
        self.parser.is_command_running()
    }

    /// Returns retained [`CommandBlockMetadata`] entries in chronological order.
    #[must_use]
    pub fn recent_metadata(&self) -> &[CommandBlockMetadata] {
        &self.metadata_by_id
    }

    /// Borrows all parsed completed command blocks stored in the underlying parser.
    #[must_use]
    pub fn completed_blocks(&self) -> &[CommandBlock] {
        self.parser.completed_blocks()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_command_metadata_durations_and_retains_bounded_history() -> Result<()> {
        let mut engine = Osc133Engine::new(
            ShellDialect::Zsh,
            Osc133StreamLimits {
                max_retained_blocks: 2,
                ..Osc133StreamLimits::default()
            },
        )?;
        engine.set_cwd("/workspace/antigravity");

        engine.process_bytes(b"\x1b]133;A\x07$ \x1b]133;B\x07echo 1\x1b]133;C\x07", 1_000)?;
        assert!(engine.is_command_running());
        engine.process_bytes(b"1\n\x1b]133;D;0\x07", 1_250)?;
        assert!(!engine.is_command_running());

        for idx in 2..=3 {
            let seq = format!("\x1b]133;A\x07$ \x1b]133;B\x07cmd{idx}\x1b]133;C\x07fail\n\x1b]133;D;1\x07");
            engine.process_bytes(seq.as_bytes(), 2_000 + idx)?;
        }

        let meta = engine.recent_metadata();
        assert_eq!(meta.len(), 2);
        assert_eq!(meta[0].block_id, 1);
        assert!(!meta[0].outcome.is_success());
        assert_eq!(meta[0].cwd.as_deref(), Some("/workspace/antigravity"));
        Ok(())
    }
}
