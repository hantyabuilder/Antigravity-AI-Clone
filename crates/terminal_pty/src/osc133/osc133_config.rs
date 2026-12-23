//! Module `terminal_pty::osc133::osc133_config`.
//!
//! Domain responsibility: FinalTerm/VSCode OSC 133/633 parser stream bounds,
//! dialect presets, and per-command block retention rules.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::osc133::osc133_types::{Osc133StreamLimits, ShellDialect};

/// Complete configuration initializing [`crate::osc133::osc133_engine::Osc133Engine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133Config {
    pub default_dialect: ShellDialect,
    pub limits: Osc133StreamLimits,
    pub strip_sequences_from_display: bool,
    pub capture_osc7_cwd: bool,
}

impl Default for Osc133Config {
    fn default() -> Self {
        Self {
            default_dialect: ShellDialect::Bash,
            limits: Osc133StreamLimits::default(),
            strip_sequences_from_display: true,
            capture_osc7_cwd: true,
        }
    }
}

impl Osc133Config {
    /// Validates nested [`Osc133StreamLimits`] memory and block retention caps.
    pub fn validate(&self) -> Result<()> {
        self.limits.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_osc133_config_limits() -> Result<()> {
        Osc133Config::default().validate()?;
        let bad = Osc133Config {
            limits: Osc133StreamLimits {
                max_retained_blocks: 0,
                ..Osc133StreamLimits::default()
            },
            ..Osc133Config::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
