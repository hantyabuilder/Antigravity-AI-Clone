//! Module `gpui_shell::renderer::renderer_types`.
//!
//! Domain responsibility: canonical GPU renderer surface descriptors, texture
//! atlas region allocation entries, blend modes, and frame batch telemetry
//! structs backing `wgpu` integration.

use crate::error::{GpuiShellError, Result};
use serde::{Deserialize, Serialize};

/// Swapchain presentation policy chosen during `wgpu::Surface` configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PresentModeKind {
    Fifo,
    FifoRelaxed,
    Mailbox,
    Immediate,
}

/// Pipeline alpha blending mode for GPU primitives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlendModeKind {
    Alpha,
    PremultipliedAlpha,
    Additive,
}

/// Texture pixel format selected for the swapchain and glyph atlas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextureFormatKind {
    Bgra8UnormSrgb,
    Rgba8UnormSrgb,
    R8Unorm,
    Rgba16Float,
}

/// Sub-rectangle allocated inside a GPU glyph or icon texture atlas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AtlasRegion {
    pub atlas_id: u32,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub page_size: u32,
}

impl AtlasRegion {
    /// Validates that the allocated tile fits cleanly inside `page_size x page_size`.
    pub fn validate(&self) -> Result<()> {
        if self.page_size == 0 || self.width == 0 || self.height == 0 {
            return Err(GpuiShellError::InvalidState(
                "atlas region and page_size must be positive".to_owned(),
            ));
        }
        if self.x.saturating_add(self.width) > self.page_size
            || self.y.saturating_add(self.height) > self.page_size
        {
            return Err(GpuiShellError::InvalidState(
                "atlas region overflows backing texture page".to_owned(),
            ));
        }
        Ok(())
    }

    /// Computes normalized UV bounds `[u_min, v_min, u_max, v_max]` for shaders.
    #[must_use]
    pub fn uv_bounds(&self) -> ([f32; 2], [f32; 2]) {
        let denom = self.page_size.max(1) as f32;
        let u0 = (self.x as f32) / denom;
        let v0 = (self.y as f32) / denom;
        let u1 = (self.x.saturating_add(self.width) as f32) / denom;
        let v1 = (self.y.saturating_add(self.height) as f32) / denom;
        ([u0, v0], [u1, v1])
    }
}

/// Capabilities queried from the OS graphics adapter for surface configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SurfaceCapabilities {
    pub adapter_name: String,
    pub max_texture_dimension_2d: u32,
    pub supported_formats: Vec<TextureFormatKind>,
    pub supported_present_modes: Vec<PresentModeKind>,
}

impl SurfaceCapabilities {
    /// Picks the lowest-latency tear-free present mode supported by the surface.
    #[must_use]
    pub fn preferred_present_mode(&self) -> PresentModeKind {
        if self.supported_present_modes.contains(&PresentModeKind::Mailbox) {
            PresentModeKind::Mailbox
        } else if self.supported_present_modes.contains(&PresentModeKind::FifoRelaxed) {
            PresentModeKind::FifoRelaxed
        } else {
            PresentModeKind::Fifo
        }
    }

    /// Picks a preferred sRGB render target format if advertised.
    #[must_use]
    pub fn preferred_srgb_format(&self) -> Option<TextureFormatKind> {
        if self.supported_formats.contains(&TextureFormatKind::Bgra8UnormSrgb) {
            Some(TextureFormatKind::Bgra8UnormSrgb)
        } else if self.supported_formats.contains(&TextureFormatKind::Rgba8UnormSrgb) {
            Some(TextureFormatKind::Rgba8UnormSrgb)
        } else {
            self.supported_formats.first().copied()
        }
    }
}

/// Per-frame GPU draw submission counters recorded for frame-pacing diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DrawBatchStats {
    pub frame_index: u64,
    pub quad_count: usize,
    pub glyph_count: usize,
    pub culled_count: usize,
    pub draw_calls: usize,
    pub uploaded_bytes: usize,
}

impl DrawBatchStats {
    /// Total primitives submitted across quads and glyphs.
    #[must_use]
    pub fn total_primitives(&self) -> usize {
        self.quad_count.saturating_add(self.glyph_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_atlas_region_and_computes_uv_bounds() -> Result<()> {
        let region = AtlasRegion {
            atlas_id: 0,
            x: 64,
            y: 128,
            width: 32,
            height: 64,
            page_size: 512,
        };
        region.validate()?;
        let (uv_min, uv_max) = region.uv_bounds();
        assert_eq!(uv_min, [0.125, 0.25]);
        assert_eq!(uv_max, [0.1875, 0.375]);

        let overflow = AtlasRegion {
            x: 500,
            ..region
        };
        assert!(overflow.validate().is_err());
        Ok(())
    }

    #[test]
    fn prefers_mailbox_and_srgb_surface_format() {
        let caps = SurfaceCapabilities {
            adapter_name: "Vulkan Adapter".to_owned(),
            max_texture_dimension_2d: 8192,
            supported_formats: vec![TextureFormatKind::Rgba8UnormSrgb, TextureFormatKind::Bgra8UnormSrgb],
            supported_present_modes: vec![PresentModeKind::Fifo, PresentModeKind::Mailbox],
        };
        assert_eq!(caps.preferred_present_mode(), PresentModeKind::Mailbox);
        assert_eq!(caps.preferred_srgb_format(), Some(TextureFormatKind::Bgra8UnormSrgb));
    }
}
