//! Module `telemetry_replay::recorder::recorder_config`.
//!
//! Domain responsibility: trace capture ring-buffer sizing, zstd compression level
//! validation, mandatory secret-redaction enforcement, and archival rotation rules.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{Result, TelemetryReplayError};

/// Compression profile applied when flushing NDJSON trace archives via `zstd`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TraceCompressionLevel {
    /// Fast real-time streaming compression (zstd level 1).
    Fast,
    /// Balanced desktop default (zstd level 3).
    #[default]
    Balanced,
    /// High ratio for bug-report export bundles (zstd level 9).
    Archive,
}

impl TraceCompressionLevel {
    /// Maps profile to numeric `zstd` compression level.
    #[must_use]
    pub const fn as_zstd_level(self) -> i32 {
        match self {
            Self::Fast => 1,
            Self::Balanced => 3,
            Self::Archive => 9,
        }
    }
}

/// Configuration controlling local deterministic execution trace recording.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecorderConfig {
    pub trace_dir: PathBuf,
    pub compression: TraceCompressionLevel,
    pub max_events_in_memory: usize,
    pub max_archive_bytes: u64,
    pub enforce_secret_redaction: bool,
    pub include_prompt_bodies: bool,
}

impl Default for RecorderConfig {
    fn default() -> Self {
        Self {
            trace_dir: PathBuf::from(".antigravity/traces"),
            compression: TraceCompressionLevel::Balanced,
            max_events_in_memory: 4096,
            max_archive_bytes: 128 * 1024 * 1024,
            enforce_secret_redaction: true,
            include_prompt_bodies: true,
        }
    }
}

impl RecorderConfig {
    /// Validates paths, buffer capacities, and redaction policy invariants.
    pub fn validate(&self) -> Result<()> {
        if self.trace_dir.as_os_str().is_empty() {
            return Err(TelemetryReplayError::InvalidState(
                "recorder trace_dir cannot be empty".to_owned(),
            ));
        }
        if self.max_events_in_memory < 16 {
            return Err(TelemetryReplayError::InvalidState(
                "max_events_in_memory must be at least 16".to_owned(),
            ));
        }
        if self.max_archive_bytes < 1024 * 1024 {
            return Err(TelemetryReplayError::InvalidState(
                "max_archive_bytes must be at least 1 MiB".to_owned(),
            ));
        }
        if self.include_prompt_bodies && !self.enforce_secret_redaction {
            return Err(TelemetryReplayError::InvalidState(
                "recording prompt bodies requires enforce_secret_redaction = true".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_recorder_config_and_enforces_redaction_with_prompts() -> Result<()> {
        let cfg = RecorderConfig::default();
        cfg.validate()?;
        assert_eq!(cfg.compression.as_zstd_level(), 3);

        let unsafe_cfg = RecorderConfig {
            enforce_secret_redaction: false,
            include_prompt_bodies: true,
            ..cfg
        };
        assert!(unsafe_cfg.validate().is_err());
        Ok(())
    }
}
