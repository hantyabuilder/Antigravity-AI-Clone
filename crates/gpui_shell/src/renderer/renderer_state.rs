//! Module `gpui_shell::renderer::renderer_state`.
//!
//! Domain responsibility: runtime frame lifecycle state, swapchain readiness,
//! surface resize dirty flags, and rolling draw-batch statistics for `gpui_shell`.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};
use crate::renderer::renderer_config::RendererConfig;
use crate::renderer::renderer_types::{DrawBatchStats, SurfaceCapabilities};

/// Readiness status of the active `wgpu` presentation surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceLifecyclePhase {
    #[default]
    Uninitialized,
    Ready,
    NeedsReconfigure,
    SurfaceLost,
}

/// Mutable state tracking frame sequencing, swapchain dimensions, and draw telemetry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RendererState {
    pub phase: SurfaceLifecyclePhase,
    pub surface_width_px: u32,
    pub surface_height_px: u32,
    pub scale_factor: f32,
    pub frame_index: u64,
    pub capabilities: SurfaceCapabilities,
    pub last_batch: DrawBatchStats,
}

impl RendererState {
    /// Initializes a new [`RendererState`] validated against `config`.
    pub fn new(
        config: &RendererConfig,
        width_px: u32,
        height_px: u32,
        scale_factor: f32,
        capabilities: SurfaceCapabilities,
    ) -> Result<Self> {
        config.validate()?;
        if width_px == 0 || height_px == 0 {
            return Err(GpuiShellError::InvalidState(
                "renderer surface dimensions must be non-zero".to_owned(),
            ));
        }
        if !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "renderer scale_factor must be finite and positive".to_owned(),
            ));
        }
        Ok(Self {
            phase: SurfaceLifecyclePhase::Ready,
            surface_width_px: width_px,
            surface_height_px: height_px,
            scale_factor,
            frame_index: 0,
            capabilities,
            last_batch: DrawBatchStats::default(),
        })
    }

    /// Marks the swapchain for reconfiguration when window pixel bounds change.
    pub fn request_resize(&mut self, width_px: u32, height_px: u32, scale_factor: f32) -> Result<()> {
        if width_px == 0 || height_px == 0 || !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "resize target requires positive dimensions and scale factor".to_owned(),
            ));
        }
        if self.surface_width_px != width_px
            || self.surface_height_px != height_px
            || (self.scale_factor - scale_factor).abs() > 0.001
        {
            self.surface_width_px = width_px;
            self.surface_height_px = height_px;
            self.scale_factor = scale_factor;
            self.phase = SurfaceLifecyclePhase::NeedsReconfigure;
            debug!(target: "gpui_shell", width_px, height_px, scale_factor, "renderer surface resize queued");
        }
        Ok(())
    }

    /// Records completion of one GPU frame submission and increments the frame index.
    pub fn record_frame(&mut self, batch: DrawBatchStats) {
        self.frame_index = self.frame_index.saturating_add(1);
        self.last_batch = batch;
        self.phase = SurfaceLifecyclePhase::Ready;
    }

    /// Marks the surface as lost so the next tick recreates the swapchain.
    pub fn mark_surface_lost(&mut self) {
        self.phase = SurfaceLifecyclePhase::SurfaceLost;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resize_triggers_reconfigure_and_frame_resets_ready() {
        let mut state = RendererState::new(
            &RendererConfig::default(),
            1280,
            800,
            2.0,
            SurfaceCapabilities::default(),
        )
        .ok();
        assert!(state.is_some());
        if let Some(ref mut st) = state {
            assert!(st.request_resize(1440, 900, 2.0).is_ok());
            assert_eq!(st.phase, SurfaceLifecyclePhase::NeedsReconfigure);
            st.record_frame(DrawBatchStats::default());
            assert_eq!(st.phase, SurfaceLifecyclePhase::Ready);
            assert_eq!(st.frame_index, 1);
        }
    }
}
