//! Module `gpui_shell::shaders::shaders_state`.
//!
//! Domain responsibility: compiled GPU shader pipeline tracking, uniform buffer
//! dirty state, and hot-reload revision counters across WGSL/MSL backends.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};
use crate::shaders::shaders_config::ShadersConfig;
use crate::shaders::shaders_types::{ShaderBackend, ShaderPipelineKind};

/// Compilation status of one shader pipeline registered in `gpui_shell`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledShaderStatus {
    pub pipeline_id: String,
    pub kind: ShaderPipelineKind,
    pub revision: u64,
    pub ready: bool,
    pub last_error: Option<String>,
}

/// Runtime shader registry and uniform dirty-tracking state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShadersState {
    pub backend: ShaderBackend,
    pub pipelines: BTreeMap<String, CompiledShaderStatus>,
    pub uniforms_dirty: bool,
    pub reload_epoch: u64,
}

impl ShadersState {
    /// Initializes shader runtime state validated against `config`.
    pub fn new(config: &ShadersConfig, backend: ShaderBackend) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            backend,
            pipelines: BTreeMap::new(),
            uniforms_dirty: true,
            reload_epoch: 0,
        })
    }

    /// Marks a shader pipeline compiled successfully at its next revision.
    pub fn mark_compiled(&mut self, pipeline_id: impl Into<String>, kind: ShaderPipelineKind) -> Result<u64> {
        let id = pipeline_id.into();
        if id.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "shader pipeline_id must not be empty".to_owned(),
            ));
        }

        let next_rev = self
            .pipelines
            .get(&id)
            .map_or(1, |entry| entry.revision.saturating_add(1));

        self.pipelines.insert(
            id.clone(),
            CompiledShaderStatus {
                pipeline_id: id,
                kind,
                revision: next_rev,
                ready: true,
                last_error: None,
            },
        );
        self.uniforms_dirty = true;
        Ok(next_rev)
    }

    /// Records a shader compile failure while keeping any previous good revision metadata.
    pub fn mark_compile_error(&mut self, pipeline_id: &str, message: impl Into<String>) {
        if let Some(entry) = self.pipelines.get_mut(pipeline_id) {
            entry.ready = false;
            entry.last_error = Some(message.into());
        }
    }

    /// Bumps reload epoch when hot-reloading shader sources during development.
    pub fn bump_reload_epoch(&mut self) -> u64 {
        self.reload_epoch = self.reload_epoch.saturating_add(1);
        self.uniforms_dirty = true;
        debug!(target: "gpui_shell", epoch = self.reload_epoch, "shader reload epoch incremented");
        self.reload_epoch
    }

    /// Returns `true` when all registered shader pipelines are compiled and ready.
    #[must_use]
    pub fn all_ready(&self) -> bool {
        !self.pipelines.is_empty() && self.pipelines.values().all(|status| status.ready)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_pipeline_compilation_and_error_recovery() {
        let mut state = ShadersState::new(&ShadersConfig::default(), ShaderBackend::Metal).ok();
        assert!(state.is_some());
        if let Some(ref mut st) = state {
            assert_eq!(st.mark_compiled("quad_fill", ShaderPipelineKind::Quad).ok(), Some(1));
            assert!(st.all_ready());
            st.mark_compile_error("quad_fill", "syntax error");
            assert!(!st.all_ready());
            assert_eq!(st.mark_compiled("quad_fill", ShaderPipelineKind::Quad).ok(), Some(2));
            assert!(st.all_ready());
        }
    }
}
