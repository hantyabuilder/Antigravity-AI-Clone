//! Direct GPU scene batcher and frame descriptor engine targeting `wgpu` + WGSL.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

/// Linear RGBA color normalized into `[0.0, 1.0]` channel ranges.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RgbaColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl RgbaColor {
    /// Creates an RGBA color from normalized floating-point components.
    #[must_use]
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Converts an `0xRRGGBB` hex literal into an opaque linear color.
    #[must_use]
    pub fn from_hex(hex: u32) -> Self {
        let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
        let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
        let b = (hex & 0xFF) as f32 / 255.0;
        Self::new(r, g, b, 1.0)
    }
}

/// Logical pixel rectangle clipped against ancestor scissor regions.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScissorRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl ScissorRect {
    /// Intersects two clip rectangles, clamping empty results to zero area.
    #[must_use]
    pub fn intersect(self, other: Self) -> Self {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 = (self.x + self.width).min(other.x + other.width);
        let y1 = (self.y + self.height).min(other.y + other.height);
        Self {
            x: x0,
            y: y0,
            width: (x1 - x0).max(0.0),
            height: (y1 - y0).max(0.0),
        }
    }
}

/// GPU-instanced rounded rectangle primitive submitted to the quad WGSL pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuadPrimitive {
    pub bounds: ScissorRect,
    pub background: RgbaColor,
    pub border_color: RgbaColor,
    pub border_width: f32,
    pub corner_radius: f32,
    pub z_index: u16,
    pub clip: ScissorRect,
}

/// GPU-instanced glyph primitive referencing a cached atlas tile.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GlyphPrimitive {
    pub bounds: ScissorRect,
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
    pub color: RgbaColor,
    pub z_index: u16,
    pub clip: ScissorRect,
}

/// Viewport geometry and DPI scale state synchronized with the swapchain surface.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ViewportConfig {
    pub logical_width: f32,
    pub logical_height: f32,
    pub scale_factor: f32,
    pub clear_color: RgbaColor,
}

impl Default for ViewportConfig {
    fn default() -> Self {
        Self {
            logical_width: 1440.0,
            logical_height: 900.0,
            scale_factor: 1.0,
            clear_color: RgbaColor::from_hex(0x0F172A),
        }
    }
}

impl ViewportConfig {
    /// Physical pixel width passed to `wgpu::SurfaceConfiguration`.
    #[must_use]
    pub fn physical_width(&self) -> u32 {
        (self.logical_width * self.scale_factor).round().max(1.0) as u32
    }

    /// Physical pixel height passed to `wgpu::SurfaceConfiguration`.
    #[must_use]
    pub fn physical_height(&self) -> u32 {
        (self.logical_height * self.scale_factor).round().max(1.0) as u32
    }
}

/// Sorted GPU draw lists ready to upload into `wgpu` instance buffers for a frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameBatch {
    pub frame_index: u64,
    pub viewport: ViewportConfig,
    pub quads: Vec<QuadPrimitive>,
    pub glyphs: Vec<GlyphPrimitive>,
}

/// Built-in WGSL shader stage used by the standalone GPU shell.
pub const QUAD_SHADER_WGSL: &str = r#"
struct Uniforms {
    viewport_size: vec2<f32>,
    _pad: vec2<f32>,
};
@group(0) @binding(0) var<uniform> uniforms: Uniforms;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(
    @location(0) pos: vec2<f32>,
    @location(1) rect_min: vec2<f32>,
    @location(2) rect_size: vec2<f32>,
    @location(3) color: vec4<f32>,
) -> VertexOut {
    let pixel = rect_min + pos * rect_size;
    let ndc = vec2<f32>(
        (pixel.x / uniforms.viewport_size.x) * 2.0 - 1.0,
        1.0 - (pixel.y / uniforms.viewport_size.y) * 2.0,
    );
    var out: VertexOut;
    out.position = vec4<f32>(ndc, 0.0, 1.0);
    out.color = color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return in.color;
}
"#;

/// Retained scene collector compiling UI primitives into sorted [`FrameBatch`] packets.
#[derive(Debug)]
pub struct RendererEngine {
    viewport: ViewportConfig,
    frame_index: u64,
    quads: Vec<QuadPrimitive>,
    glyphs: Vec<GlyphPrimitive>,
    clip_stack: Vec<ScissorRect>,
}

impl RendererEngine {
    /// Initializes a new renderer engine after validating viewport bounds.
    pub fn new(viewport: ViewportConfig) -> Result<Self> {
        if viewport.logical_width <= 0.0 || viewport.logical_height <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "viewport dimensions must be strictly positive".to_owned(),
            ));
        }
        if viewport.scale_factor <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "viewport scale_factor must be strictly positive".to_owned(),
            ));
        }
        let root_clip = ScissorRect {
            x: 0.0,
            y: 0.0,
            width: viewport.logical_width,
            height: viewport.logical_height,
        };
        Ok(Self {
            viewport,
            frame_index: 0,
            quads: Vec::new(),
            glyphs: Vec::new(),
            clip_stack: vec![root_clip],
        })
    }

    /// Updates swapchain viewport dimensions and resets the root clip region.
    pub fn resize(&mut self, logical_width: f32, logical_height: f32, scale_factor: f32) -> Result<()> {
        if logical_width <= 0.0 || logical_height <= 0.0 || scale_factor <= 0.0 {
            return Err(GpuiShellError::InvalidState(
                "resize dimensions and scale factor must be positive".to_owned(),
            ));
        }
        self.viewport.logical_width = logical_width;
        self.viewport.logical_height = logical_height;
        self.viewport.scale_factor = scale_factor;
        self.clip_stack.clear();
        self.clip_stack.push(ScissorRect {
            x: 0.0,
            y: 0.0,
            width: logical_width,
            height: logical_height,
        });
        Ok(())
    }

    /// Pushes a nested clip rectangle intersected with the active scissor region.
    pub fn push_clip(&mut self, rect: ScissorRect) {
        let intersected = self.current_clip().intersect(rect);
        self.clip_stack.push(intersected);
    }

    /// Pops the innermost clip rectangle while preserving the root viewport clip.
    pub fn pop_clip(&mut self) {
        if self.clip_stack.len() > 1 {
            self.clip_stack.pop();
        }
    }

    /// Appends a rounded rectangle primitive using the active clip region.
    pub fn push_quad(
        &mut self,
        bounds: ScissorRect,
        background: RgbaColor,
        border_color: RgbaColor,
        border_width: f32,
        corner_radius: f32,
        z_index: u16,
    ) {
        let clip = self.current_clip();
        let visible = bounds.intersect(clip);
        if visible.width <= 0.0 || visible.height <= 0.0 {
            return;
        }
        self.quads.push(QuadPrimitive {
            bounds,
            background,
            border_color,
            border_width: border_width.max(0.0),
            corner_radius: corner_radius.max(0.0),
            z_index,
            clip,
        });
    }

    /// Appends a glyph atlas primitive using the active clip region.
    pub fn push_glyph(&mut self, glyph: GlyphPrimitive) {
        let clip = self.current_clip();
        let visible = glyph.bounds.intersect(clip);
        if visible.width <= 0.0 || visible.height <= 0.0 {
            return;
        }
        self.glyphs.push(GlyphPrimitive { clip, ..glyph });
    }

    /// Finalizes the frame by sorting draw lists by `z_index` and resetting collectors.
    pub fn finish_frame(&mut self) -> FrameBatch {
        let mut quads = std::mem::take(&mut self.quads);
        let mut glyphs = std::mem::take(&mut self.glyphs);
        quads.sort_by_key(|q| q.z_index);
        glyphs.sort_by_key(|g| g.z_index);

        let frame_index = self.frame_index;
        self.frame_index = self.frame_index.saturating_add(1);
        debug!(
            target: "gpui_shell",
            frame_index,
            quads = quads.len(),
            glyphs = glyphs.len(),
            "finished GPU frame batch"
        );
        FrameBatch {
            frame_index,
            viewport: self.viewport,
            quads,
            glyphs,
        }
    }

    /// Returns the active top-of-stack scissor rectangle.
    #[must_use]
    pub fn current_clip(&self) -> ScissorRect {
        self.clip_stack.last().copied().unwrap_or(ScissorRect {
            x: 0.0,
            y: 0.0,
            width: self.viewport.logical_width,
            height: self.viewport.logical_height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn culls_offscreen_quads_and_sorts_by_z_index() -> Result<()> {
        let mut renderer = RendererEngine::new(ViewportConfig::default())?;
        renderer.push_quad(
            ScissorRect { x: 10.0, y: 10.0, width: 100.0, height: 40.0 },
            RgbaColor::from_hex(0xFFFFFF),
            RgbaColor::from_hex(0xCBD5E1),
            1.0,
            6.0,
            10,
        );
        renderer.push_quad(
            ScissorRect { x: 0.0, y: 0.0, width: 1440.0, height: 900.0 },
            RgbaColor::from_hex(0x0F172A),
            RgbaColor::from_hex(0x0F172A),
            0.0,
            0.0,
            1,
        );
        renderer.push_quad(
            ScissorRect { x: 2000.0, y: 0.0, width: 50.0, height: 50.0 },
            RgbaColor::from_hex(0xEF4444),
            RgbaColor::from_hex(0xEF4444),
            0.0,
            0.0,
            2,
        );

        let batch = renderer.finish_frame();
        assert_eq!(batch.quads.len(), 2);
        assert_eq!(batch.quads[0].z_index, 1);
        assert_eq!(batch.quads[1].z_index, 10);
        Ok(())
    }
}
