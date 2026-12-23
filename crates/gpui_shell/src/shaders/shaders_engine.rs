//! Module `gpui_shell::shaders::shaders_engine`.
//!
//! Domain responsibility: WGSL shader catalog, entry-point validation, and
//! 16-byte WebGPU uniform alignment checks for GPU-accelerated UI rendering.

use crate::error::{GpuiShellError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Built-in WGSL shader for anti-aliased rounded quads with borders.
pub const WGSL_QUAD_SHADER: &str = r#"
struct Uniforms {
    viewport_size: vec2<f32>,
    _pad: vec2<f32>,
};
@group(0) @binding(0) var<uniform> u: Uniforms;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) local_uv: vec2<f32>,
    @location(2) radius: f32,
};

@vertex
fn vs_main(@location(0) rect: vec4<f32>, @location(1) color: vec4<f32>, @location(2) radius: f32) -> VsOut {
    var out: VsOut;
    let ndc = (rect.xy / u.viewport_size) * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);
    out.pos = vec4<f32>(ndc, 0.0, 1.0);
    out.color = color;
    out.local_uv = rect.zw;
    out.radius = radius;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let dist = length(max(abs(in.local_uv) - vec2<f32>(1.0 - in.radius), vec2<f32>(0.0)));
    let alpha = 1.0 - smoothstep(in.radius - 0.02, in.radius + 0.02, dist);
    return vec4<f32>(in.color.rgb, in.color.a * alpha);
}
"#;

/// Built-in WGSL shader for monochrome/subpixel text glyph atlas quads.
pub const WGSL_GLYPH_SHADER: &str = r#"
@group(0) @binding(0) var atlas_tex: texture_2d<f32>;
@group(0) @binding(1) var atlas_sampler: sampler;

struct GlyphOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec4<f32>,
};

@vertex
fn vs_main(@location(0) ndc_pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) tint: vec4<f32>) -> GlyphOut {
    var out: GlyphOut;
    out.pos = vec4<f32>(ndc_pos, 0.0, 1.0);
    out.uv = uv;
    out.tint = tint;
    return out;
}

@fragment
fn fs_main(in: GlyphOut) -> @location(0) vec4<f32> {
    let coverage = textureSample(atlas_tex, atlas_sampler, in.uv).r;
    return vec4<f32>(in.tint.rgb, in.tint.a * coverage);
}
"#;

/// Descriptor for a registered WGSL shader pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShaderDescriptor {
    pub name: String,
    pub source: String,
    pub vertex_entry: String,
    pub fragment_entry: String,
    pub uniform_size_bytes: usize,
    pub source_hash: u64,
}

/// Validates and stores WGSL shader sources for `wgpu` pipeline creation.
#[derive(Debug, Clone, Default)]
pub struct ShadersEngine {
    registry: BTreeMap<String, ShaderDescriptor>,
}

impl ShadersEngine {
    /// Creates an empty shader registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            registry: BTreeMap::new(),
        }
    }

    /// Creates a registry preloaded with the built-in quad and glyph WGSL shaders.
    pub fn with_builtins() -> Result<Self> {
        let mut engine = Self::new();
        engine.register("ui_quad", WGSL_QUAD_SHADER, "vs_main", "fs_main", 16)?;
        engine.register("ui_glyph", WGSL_GLYPH_SHADER, "vs_main", "fs_main", 0)?;
        debug!(target: "gpui_shell", count = engine.len(), "loaded builtin WGSL shaders");
        Ok(engine)
    }

    /// Validates entry points and uniform 16-byte WebGPU alignment before storing.
    pub fn register(
        &mut self,
        name: &str,
        source: &str,
        vertex_entry: &str,
        fragment_entry: &str,
        uniform_size_bytes: usize,
    ) -> Result<u64> {
        if name.trim().is_empty() || source.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "shader name and WGSL source must not be empty".to_owned(),
            ));
        }
        if uniform_size_bytes % 16 != 0 {
            return Err(GpuiShellError::InvalidState(format!(
                "uniform buffer size ({uniform_size_bytes}) for shader '{name}' must be 16-byte aligned"
            )));
        }
        if !source.contains("@vertex") || !source.contains(&format!("fn {vertex_entry}(")) {
            return Err(GpuiShellError::InvalidState(format!(
                "shader '{name}' is missing vertex entry '{vertex_entry}'"
            )));
        }
        if !source.contains("@fragment") || !source.contains(&format!("fn {fragment_entry}(")) {
            return Err(GpuiShellError::InvalidState(format!(
                "shader '{name}' is missing fragment entry '{fragment_entry}'"
            )));
        }
        let hash = fnv1a_64(source.as_bytes());
        self.registry.insert(
            name.to_owned(),
            ShaderDescriptor {
                name: name.to_owned(),
                source: source.to_owned(),
                vertex_entry: vertex_entry.to_owned(),
                fragment_entry: fragment_entry.to_owned(),
                uniform_size_bytes,
                source_hash: hash,
            },
        );
        Ok(hash)
    }

    /// Fetches a shader descriptor by logical name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&ShaderDescriptor> {
        self.registry.get(name)
    }

    /// Lists all registered shader names in sorted order.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.registry.keys().map(String::as_str).collect()
    }

    /// Number of registered shaders.
    #[must_use]
    pub fn len(&self) -> usize {
        self.registry.len()
    }

    /// Returns true if no shaders are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.registry.is_empty()
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_builtins_with_valid_hashes() -> Result<()> {
        let engine = ShadersEngine::with_builtins()?;
        assert_eq!(engine.len(), 2);
        let quad = engine.get("ui_quad");
        assert!(quad.is_some());
        assert!(quad.map_or(0, |q| q.source_hash) != 0);
        Ok(())
    }

    #[test]
    fn rejects_unaligned_uniforms_and_missing_entry_points() {
        let mut engine = ShadersEngine::new();
        assert!(engine.register("bad_align", WGSL_QUAD_SHADER, "vs_main", "fs_main", 12).is_err());
        assert!(engine.register("missing_fs", WGSL_QUAD_SHADER, "vs_main", "no_such_fs", 16).is_err());
    }
}
