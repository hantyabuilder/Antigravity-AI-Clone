//! Language server adapter registry mapping files to `rust-analyzer`, `vtsls`, `pyright`, and `gopls`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::debug;

use crate::error::{LspClientError, Result};

/// Launch specification for a managed LSP 3.17 server binary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerAdapterSpec {
    pub id: String,
    pub command: String,
    pub args: Vec<String>,
    pub file_extensions: Vec<String>,
    pub root_markers: Vec<String>,
    pub initialization_options: Value,
}

/// Registry resolving file paths and project roots to appropriate language server adapters.
#[derive(Debug, Clone, Default)]
pub struct ServersEngine {
    adapters: BTreeMap<String, ServerAdapterSpec>,
}

impl ServersEngine {
    /// Creates an empty adapter registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Initializes the registry with defaults for Rust, TypeScript/JS, Python, and Go.
    #[must_use]
    pub fn with_defaults() -> Self {
        let mut engine = Self::new();
        let defaults = [
            ServerAdapterSpec {
                id: "rust-analyzer".to_owned(),
                command: "rust-analyzer".to_owned(),
                args: Vec::new(),
                file_extensions: vec!["rs".to_owned()],
                root_markers: vec!["Cargo.toml".to_owned(), "rust-project.json".to_owned()],
                initialization_options: json!({
                    "check": { "command": "clippy" },
                    "cargo": { "allFeatures": true }
                }),
            },
            ServerAdapterSpec {
                id: "vtsls".to_owned(),
                command: "vtsls".to_owned(),
                args: vec!["--stdio".to_owned()],
                file_extensions: vec![
                    "ts".to_owned(),
                    "tsx".to_owned(),
                    "js".to_owned(),
                    "jsx".to_owned(),
                ],
                root_markers: vec!["tsconfig.json".to_owned(), "package.json".to_owned()],
                initialization_options: json!({}),
            },
            ServerAdapterSpec {
                id: "pyright".to_owned(),
                command: "pyright-langserver".to_owned(),
                args: vec!["--stdio".to_owned()],
                file_extensions: vec!["py".to_owned(), "pyi".to_owned()],
                root_markers: vec![
                    "pyproject.toml".to_owned(),
                    "pyrightconfig.json".to_owned(),
                    "requirements.txt".to_owned(),
                ],
                initialization_options: json!({}),
            },
            ServerAdapterSpec {
                id: "gopls".to_owned(),
                command: "gopls".to_owned(),
                args: vec!["serve".to_owned()],
                file_extensions: vec!["go".to_owned()],
                root_markers: vec!["go.work".to_owned(), "go.mod".to_owned()],
                initialization_options: json!({}),
            },
        ];
        for spec in defaults {
            engine.adapters.insert(spec.id.clone(), spec);
        }
        engine
    }

    /// Registers or overrides a language server adapter specification.
    pub fn register(&mut self, spec: ServerAdapterSpec) -> Result<()> {
        if spec.id.trim().is_empty() || spec.command.trim().is_empty() {
            return Err(LspClientError::InvalidState(
                "LSP adapter id and command cannot be empty".to_owned(),
            ));
        }
        if spec.file_extensions.is_empty() {
            return Err(LspClientError::InvalidState(format!(
                "LSP adapter '{}' must declare at least one file extension",
                spec.id
            )));
        }
        debug!(target: "lsp_client", server = %spec.id, "registered LSP server adapter");
        self.adapters.insert(spec.id.clone(), spec);
        Ok(())
    }

    /// Matches a source file path to the registered adapter handling its extension.
    #[must_use]
    pub fn adapter_for_path(&self, path: &Path) -> Option<&ServerAdapterSpec> {
        let ext = path.extension()?.to_str()?.to_lowercase();
        self.adapters
            .values()
            .find(|spec| spec.file_extensions.iter().any(|e| e.to_lowercase() == ext))
    }

    /// Walks ancestor directories of `file_path` searching for an adapter's root marker file.
    #[must_use]
    pub fn find_root_dir<F>(&self, spec: &ServerAdapterSpec, file_path: &Path, mut exists: F) -> Option<PathBuf>
    where
        F: FnMut(&Path) -> bool,
    {
        let start = if file_path.is_file() {
            file_path.parent()?
        } else {
            file_path
        };
        for dir in start.ancestors() {
            for marker in &spec.root_markers {
                if exists(&dir.join(marker)) {
                    return Some(dir.to_path_buf());
                }
            }
        }
        None
    }

    /// Lists all registered adapter specs ordered by server ID.
    #[must_use]
    pub fn list(&self) -> Vec<&ServerAdapterSpec> {
        self.adapters.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_default_adapters_and_detects_workspace_root() -> Result<()> {
        let servers = ServersEngine::with_defaults();
        let rs = servers
            .adapter_for_path(Path::new("/repo/crates/editor_core/src/lib.rs"))
            .ok_or_else(|| LspClientError::NotFound("rust-analyzer missing".to_owned()))?;
        assert_eq!(rs.id, "rust-analyzer");

        let ts = servers
            .adapter_for_path(Path::new("src/App.tsx"))
            .ok_or_else(|| LspClientError::NotFound("vtsls missing".to_owned()))?;
        assert_eq!(ts.id, "vtsls");

        let root = servers.find_root_dir(
            rs,
            Path::new("/repo/crates/editor_core/src"),
            |candidate| candidate == Path::new("/repo/Cargo.toml"),
        );
        assert_eq!(root, Some(PathBuf::from("/repo")));
        Ok(())
    }
}
