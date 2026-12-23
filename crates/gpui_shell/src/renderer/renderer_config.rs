//! Module `gpui_shell::renderer::renderer_config`.
//!
//! Domain responsibility: GPU surface/swapchain sizing, atlas texture budgets,
//! frame-pacing targets (60/120 Hz), MSAA sample counts, and damage-rect culling
//! knobs configuring the `wgpu` GPUI renderer backend.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::window::window_types::PresentPolicy;

/// Hardware adapter preference when selecting a GPU device via `wgpu`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GpuPowerPreference {
    LowPower,
    #[default]
    HighPerformance,
}

/// Configuration controlling swapchain presentation, glyph atlas sizing, and frame budgets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererConfig {
    pub power_preference: GpuPowerPreference,
    pub present_policy: PresentPolicy,
    pub target_fps: u32,
    pub msaa_samples: u8,
    pub glyph_atlas_size_px: u32,
    pub max_draw_calls_per_frame: usize,
    pub enable_damage_tracking: bool,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self {
            power_preference: GpuPowerPreference::HighPerformance,
            present_policy: PresentPolicy::FifoVsync,
            target_fps: 120,
            msaa_samples: 4,
            glyph_atlas_size_px: 2048,
            max_draw_calls_per_frame: 4096,
            enable_damage_tracking: true,
        }
    }
}

impl RendererConfig {
    /// Preset favoring battery efficiency on integrated laptop GPUs.
    #[must_use]
    pub fn power_saver() -> Self {
        Self {
            power_preference: GpuPowerPreference::LowPower,
            target_fps: 60,
            msaa_samples: 1,
            ..Self::default()
        }
    }

    /// Validates swapchain FPS, supported MSAA sample counts, and power-of-two atlas dimensions.
    pub fn validate(&self) -> Result<()> {
        if self.target_fps == 0 || self.target_fps > 480 {
            return Err(GpuiShellError::InvalidState(
                "renderer target_fps must be within 1..=480".to_owned(),
            ));
        }
        if !matches!(self.msaa_samples, 1 | 2 | 4) {
            return Err(GpuiShellError::InvalidState(
                "renderer msaa_samples must be 1, 2, or 4".to_owned(),
            ));
        }
        if !self.glyph_atlas_size_px.is_power_of_two() || self.glyph_atlas_size_px < 512 {
            return Err(GpuiShellError::InvalidState(
                "glyph_atlas_size_px must be a power of two >= 512".to_owned(),
            ));
        }
        if self.max_draw_calls_per_frame == 0 {
            return Err(GpuiShellError::InvalidState(
                "max_draw_calls_per_frame must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }

    /// Nominal frame budget duration in microseconds for pacing checks.
    #[must_use]
    pub const fn frame_budget_us(&self) -> u64 {
        if self.target_fps == 0 {
            0
        } else {
            1_000_000 / (self.target_fps as u64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_renderer_presets_and_atlas_bounds() -> Result<()> {
        let def = RendererConfig::default();
        def.validate()?;
        assert_eq!(def.frame_budget_us(), 8_333);
        RendererConfig::power_saver().validate()?;

        let bad_msaa = RendererConfig {
            msaa_samples: 3,
            ..def.clone()
        };
        assert!(bad_msaa.validate().is_err());

        let bad_atlas = RendererConfig {
            glyph_atlas_size_px: 1000,
            ..def
        };
        assert!(bad_atlas.validate().is_err());
        Ok(())
    }
}
