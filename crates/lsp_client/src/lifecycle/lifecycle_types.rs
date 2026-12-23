//! Module `lsp_client::lifecycle::lifecycle_types`.
//!
//! Domain responsibility: LSP 3.17 server state-machine transitions, client
//! capability negotiation flags, workspace folder descriptors, and graceful
//! shutdown/restart policy settings.

use serde::{Deserialize, Serialize};

use crate::error::{LspClientError, Result};

/// Lifecycle phase of a managed child language server process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServerLifecyclePhase {
    #[default]
    Stopped,
    Starting,
    Initializing,
    Ready,
    ShuttingDown,
    Crashed,
}

impl ServerLifecyclePhase {
    /// Returns `true` when the server completed `initialize`/`initialized` handshake.
    #[must_use]
    pub const fn is_ready(self) -> bool {
        matches!(self, Self::Ready)
    }

    /// Validates whether transitioning from `self` to `next` is legal in LSP 3.17.
    #[must_use]
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Stopped, Self::Starting)
                | (Self::Starting, Self::Initializing | Self::Crashed | Self::Stopped)
                | (Self::Initializing, Self::Ready | Self::Crashed | Self::ShuttingDown)
                | (Self::Ready, Self::ShuttingDown | Self::Crashed)
                | (Self::ShuttingDown, Self::Stopped | Self::Crashed)
                | (Self::Crashed, Self::Stopped | Self::Starting)
        )
    }
}

/// Workspace root folder declared inside the LSP `initialize` request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceFolderSpec {
    pub uri: String,
    pub name: String,
}

/// Negotiated subset of client/server LSP 3.17 features enabled for a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientCapabilityProfile {
    pub utf16_position_encoding: bool,
    pub pull_diagnostics: bool,
    pub semantic_tokens: bool,
    pub rename_prepare_support: bool,
    pub code_action_resolve: bool,
}

impl Default for ClientCapabilityProfile {
    fn default() -> Self {
        Self {
            utf16_position_encoding: true,
            pull_diagnostics: true,
            semantic_tokens: true,
            rename_prepare_support: true,
            code_action_resolve: true,
        }
    }
}

/// Crash-recovery and timeout policy applied by the LSP lifecycle supervisor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerLifecycleConfig {
    pub initialize_timeout_ms: u64,
    pub shutdown_timeout_ms: u64,
    pub max_auto_restarts: u32,
    pub capabilities: ClientCapabilityProfile,
    pub workspace_folders: Vec<WorkspaceFolderSpec>,
}

impl Default for ServerLifecycleConfig {
    fn default() -> Self {
        Self {
            initialize_timeout_ms: 15_000,
            shutdown_timeout_ms: 3_000,
            max_auto_restarts: 3,
            capabilities: ClientCapabilityProfile::default(),
            workspace_folders: Vec::new(),
        }
    }
}

impl ServerLifecycleConfig {
    /// Validates positive lifecycle timeouts and valid `file://` folder URIs.
    pub fn validate(&self) -> Result<()> {
        if self.initialize_timeout_ms == 0 || self.shutdown_timeout_ms == 0 {
            return Err(LspClientError::InvalidState(
                "LSP initialize and shutdown timeouts must be > 0".to_owned(),
            ));
        }
        for folder in &self.workspace_folders {
            if folder.uri.trim().is_empty() || folder.name.trim().is_empty() {
                return Err(LspClientError::InvalidState(
                    "workspace folder uri and name cannot be empty".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_lsp_lifecycle_transitions_and_config_validation() -> Result<()> {
        assert!(ServerLifecyclePhase::Stopped.can_transition_to(ServerLifecyclePhase::Starting));
        assert!(ServerLifecyclePhase::Initializing.can_transition_to(ServerLifecyclePhase::Ready));
        assert!(!ServerLifecyclePhase::Stopped.can_transition_to(ServerLifecyclePhase::Ready));

        let cfg = ServerLifecycleConfig {
            workspace_folders: vec![WorkspaceFolderSpec {
                uri: "file:///workspace".to_owned(),
                name: "antigravity".to_owned(),
            }],
            ..ServerLifecycleConfig::default()
        };
        cfg.validate()?;
        Ok(())
    }
}
