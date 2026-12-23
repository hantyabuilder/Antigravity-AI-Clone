//! Module `gpui_shell::shaders::shaders_config`.
//!
//! Domain responsibility: pipeline cache sizing, subpixel anti-aliasing gamma,
//! blur kernel limits, and WGSL/MSL hot-reload toggles for GPUI GPU shaders.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};
use crate::shaders::shaders_types::ShaderBackend;

/// Runtime configuration controlling shader compilation, gamma, and blur effects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShadersConfig {
    pub backend: ShaderBackend,
    pub max_cached_pipelines: usize,
    pub subpixel_aa: bool,
    pub text_gamma: f32,
    pub max_blur_radius_px: f32,
    pub enable_pipeline_cache_disk: bool,
}

impl Default for ShadersConfig {
    fn default() -> Self {
        Self {
            backend: ShaderBackend::Wgsl,
            max_cached_pipelines: 64,
            subpixel_aa: true,
            text_gamma: 1.8,
            max_blur_radius_px: 32.0,
            enable_pipeline_cache_disk: true,
        }
    }
}

impl ShadersConfig {
    /// Validates finite shader gamma, non-negative blur radius, and pipeline cache caps.
    pub fn validate(&self) -> Result<()> {
        if self.max_cached_pipelines == 0 {
            return Err(GpuiShellError::InvalidState(
                "shaders max_cached_pipelines must be > 0".to_owned(),
            ));
        }
        if !self.text_gamma.is_finite() || self.text_gamma < 1.0 || self.text_gamma > 3.0 {
            return Err(GpuiShellError::InvalidState(
                "shaders text_gamma must be finite within [1.0, 3.0]".to_owned(),
            ));
        }
        if !self.max_blur_radius_px.is_finite()
            || self.max_blur_radius_px < 0.0
            || self.max_blur_radius_px > 128.0
        {
            return Err(GpuiShellError::InvalidState(
                "shaders max_blur_radius_px must be finite within [0.0, 128.0]".to_owned(),
            ));
        }
        Ok(())
    }

    /// Clamps a requested backdrop-blur radius into the configured GPU shader ceiling.
    #[must_use]
    pub fn clamp_blur_radius(&self, requested_px: f32) -> f32 {
        if !requested_px.is_finite() {
            return 0.0;
        }
        requested_px.clamp(0.0, self.max_blur_radius_px)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_shader_config_and_clamps_blur_radius() -> Result<()> {
        let cfg = ShadersConfig::default();
        cfg.validate()?;
        assert!((cfg.clamp_blur_radius(64.0) - 32.0).abs() < f32::EPSILON);
        assert!((cfg.clamp_blur_radius(-4.0) - 0.0).abs() < f32::EPSILON);

        let bad_gamma = ShadersConfig {
            text_gamma: 0.5,
            ..cfg
        };
        assert!(bad_gamma.validate().is_err());
        Ok(())
    }
}
