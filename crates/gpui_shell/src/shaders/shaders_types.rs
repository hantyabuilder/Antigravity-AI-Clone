//! Module `gpui_shell::shaders::shaders_types`.
//!
//! Domain responsibility: GPU shader pipeline definitions, quad/glyph/blur
//! uniform layouts, scissor clip bounds, blend modes, and shader compilation
//! diagnostics for the GPUI Metal/Vulkan renderer.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

/// Target graphics backend shader stage syntax.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShaderBackend {
    #[default]
    Wgsl,
    MetalMsl,
    SpirvGlsl,
}

/// Built-in GPUI pipeline specialized for UI primitives or glyph atlases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShaderPipelineKind {
    RoundedQuad,
    SubpixelGlyph,
    ColorEmoji,
    LinearGradient,
    BackdropBlur,
    DropShadow,
}

/// Alpha compositing mode applied during fragment blending.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlendMode {
    #[default]
    PremultipliedAlpha,
    StraightAlpha,
    Additive,
    Opaque,
}

/// Axis-aligned pixel scissor rectangle constraining fragment emission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScissorRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl ScissorRect {
    /// Returns `true` when the scissor box has non-zero area.
    #[must_use]
    pub const fn is_non_empty(self) -> bool {
        self.width > 0 && self.height > 0
    }

    /// Computes the overlapping intersection of two scissor rectangles, if non-empty.
    #[must_use]
    pub fn intersect(self, other: Self) -> Option<Self> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = self
            .x
            .saturating_add(self.width)
            .min(other.x.saturating_add(other.width));
        let bottom = self
            .y
            .saturating_add(self.height)
            .min(other.y.saturating_add(other.height));

        if right <= left || bottom <= top {
            return None;
        }
        Some(Self {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        })
    }
}

/// Global per-frame viewport uniform buffer uploaded before draw-call encoding.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ViewportUniforms {
    pub width_px: f32,
    pub height_px: f32,
    pub scale_factor: f32,
    pub gamma: f32,
}

impl Default for ViewportUniforms {
    fn default() -> Self {
        Self {
            width_px: 1440.0,
            height_px: 900.0,
            scale_factor: 2.0,
            gamma: 1.8,
        }
    }
}

impl ViewportUniforms {
    /// Validates finite positive viewport dimensions, DPI scale factor, and gamma.
    pub fn validate(&self) -> Result<()> {
        if !self.width_px.is_finite()
            || !self.height_px.is_finite()
            || self.width_px <= 0.0
            || self.height_px <= 0.0
        {
            return Err(GpuiShellError::InvalidState(
                "viewport width_px and height_px must be finite positive numbers".to_owned(),
            ));
        }
        if !self.scale_factor.is_finite() || self.scale_factor <= 0.0 || self.scale_factor > 8.0 {
            return Err(GpuiShellError::InvalidState(
                "scale_factor must be finite within (0.0, 8.0]".to_owned(),
            ));
        }
        if !self.gamma.is_finite() || self.gamma < 1.0 || self.gamma > 3.0 {
            return Err(GpuiShellError::InvalidState(
                "gamma must be finite within [1.0, 3.0]".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Per-instance quad shader payload aligned for 16-byte GPU buffer packing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuadInstanceUniform {
    pub origin_px: [f32; 2],
    pub size_px: [f32; 2],
    pub corner_radii_px: [f32; 4],
    pub fill_rgba: [f32; 4],
    pub border_rgba: [f32; 4],
    pub border_width_px: f32,
}

/// Compiled pipeline descriptor stored in the GPU resource cache.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShaderProgramSpec {
    pub name: String,
    pub backend: ShaderBackend,
    pub kind: ShaderPipelineKind,
    pub blend_mode: BlendMode,
    pub vertex_entry: String,
    pub fragment_entry: String,
    pub source_hash: u64,
}

impl ShaderProgramSpec {
    /// Validates non-empty program name and shader entry points.
    pub fn validate(&self) -> Result<()> {
        if self.name.trim().is_empty()
            || self.vertex_entry.trim().is_empty()
            || self.fragment_entry.trim().is_empty()
        {
            return Err(GpuiShellError::InvalidState(
                "shader program name and entry points must not be empty".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_scissor_intersections_and_validates_uniforms() -> Result<()> {
        let outer = ScissorRect {
            x: 10,
            y: 20,
            width: 200,
            height: 100,
        };
        let inner = ScissorRect {
            x: 50,
            y: 40,
            width: 300,
            height: 50,
        };
        let clipped = outer.intersect(inner);
        assert_eq!(
            clipped,
            Some(ScissorRect {
                x: 50,
                y: 40,
                width: 160,
                height: 50,
            })
        );
        let disjoint = ScissorRect {
            x: 400,
            y: 0,
            width: 20,
            height: 20,
        };
        assert!(outer.intersect(disjoint).is_none());

        ViewportUniforms::default().validate()?;
        let bad = ViewportUniforms {
            scale_factor: 0.0,
            ..ViewportUniforms::default()
        };
        assert!(bad.validate().is_err());

        let spec = ShaderProgramSpec {
            name: "rounded_quad".to_owned(),
            backend: ShaderBackend::Wgsl,
            kind: ShaderPipelineKind::RoundedQuad,
            blend_mode: BlendMode::PremultipliedAlpha,
            vertex_entry: "vs_main".to_owned(),
            fragment_entry: "fs_main".to_owned(),
            source_hash: 0xdead_beef,
        };
        spec.validate()?;
        Ok(())
    }
}
