//! Module `browser_subagent::screencast::screencast_types`.
//!
//! Domain responsibility: CDP `Page.startScreencast` frame stream encoding,
//! resolution caps, ring-buffer retention limits, and frame telemetry snapshots.

use serde::{Deserialize, Serialize};

use crate::error::{BrowserSubagentError, Result};

/// Image format streamed by CDP `Page.startScreencast` frame notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreencastFormat {
    #[default]
    Jpeg,
    Png,
}

/// Parameters starting an adaptive CDP screencast recording session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastStartParams {
    pub format: ScreencastFormat,
    pub quality: u8,
    pub max_width: u32,
    pub max_height: u32,
    pub every_nth_frame: u32,
}

impl Default for ScreencastStartParams {
    fn default() -> Self {
        Self {
            format: ScreencastFormat::Jpeg,
            quality: 80,
            max_width: 1280,
            max_height: 720,
            every_nth_frame: 2,
        }
    }
}

impl ScreencastStartParams {
    /// Validates JPEG quality `[1..=100]`, positive resolution caps, and cadence.
    pub fn validate(&self) -> Result<()> {
        if self.quality == 0 || self.quality > 100 {
            return Err(BrowserSubagentError::InvalidState(
                "screencast quality must be within 1..=100".to_owned(),
            ));
        }
        if self.max_width == 0 || self.max_height == 0 || self.every_nth_frame == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "screencast max_width, max_height, and every_nth_frame must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Metadata header paired with each decoded screencast frame retained in memory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastFrameMeta {
    pub session_id: u64,
    pub timestamp_ms: u64,
    pub width: u32,
    pub height: u32,
    pub byte_len: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_screencast_start_params() -> Result<()> {
        ScreencastStartParams::default().validate()?;
        let bad_q = ScreencastStartParams {
            quality: 101,
            ..ScreencastStartParams::default()
        };
        assert!(bad_q.validate().is_err());
        Ok(())
    }
}
