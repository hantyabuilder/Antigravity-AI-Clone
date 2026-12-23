//! Module `browser_subagent::som_annotator::som_annotator_config`.
//!
//! Domain responsibility: Set-of-Mark SVG overlay generation limits, palette
//! presets, and mark numbering policies for vision-grounded browser QA.

use serde::{Deserialize, Serialize};

use crate::error::{BrowserSubagentError, Result};
use crate::som_annotator::som_annotator_types::SomAnnotatorConfig;

/// High-contrast Set-of-Mark runtime presets and overlay output settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SomOverlayRuntimeConfig {
    pub annotator: SomAnnotatorConfig,
    pub emit_svg_legend: bool,
    pub badge_corner_radius_px: f32,
    pub high_contrast_mode: bool,
}

impl Default for SomOverlayRuntimeConfig {
    fn default() -> Self {
        Self {
            annotator: SomAnnotatorConfig::default(),
            emit_svg_legend: true,
            badge_corner_radius_px: 3.0,
            high_contrast_mode: false,
        }
    }
}

impl SomOverlayRuntimeConfig {
    /// Validates nested [`SomAnnotatorConfig`] bounds and finite corner radii.
    pub fn validate(&self) -> Result<()> {
        self.annotator.validate()?;
        if !self.badge_corner_radius_px.is_finite() || self.badge_corner_radius_px < 0.0 {
            return Err(BrowserSubagentError::InvalidState(
                "SoM badge_corner_radius_px must be finite and >= 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_som_overlay_runtime_config() -> Result<()> {
        SomOverlayRuntimeConfig::default().validate()?;
        let neg = SomOverlayRuntimeConfig {
            badge_corner_radius_px: -1.0,
            ..SomOverlayRuntimeConfig::default()
        };
        assert!(neg.validate().is_err());
        Ok(())
    }
}
