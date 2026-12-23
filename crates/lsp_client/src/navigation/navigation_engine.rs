//! Module `lsp_client::navigation::navigation_engine`.
//!
//! Domain responsibility: LSP 3.17 navigation request builders, `Location` /
//! `LocationLink` normalization, UTF-16 to UTF-8 offset conversion, deterministic
//! target deduplication, and context-snippet extraction.

use crate::error::{LspClientError, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use tracing::debug;

/// LSP navigation operation kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NavigationKind {
    Definition,
    Declaration,
    TypeDefinition,
    Implementation,
    References,
}

impl NavigationKind {
    /// Returns the canonical LSP JSON-RPC method name.
    #[must_use]
    pub fn method_name(&self) -> &'static str {
        match self {
            Self::Definition => "textDocument/definition",
            Self::Declaration => "textDocument/declaration",
            Self::TypeDefinition => "textDocument/typeDefinition",
            Self::Implementation => "textDocument/implementation",
            Self::References => "textDocument/references",
        }
    }
}

/// Zero-based LSP line/UTF-16 character coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LspPosition {
    pub line: u32,
    pub character: u32,
}

/// Half-open LSP range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LspRange {
    pub start: LspPosition,
    pub end: LspPosition,
}

/// Normalized navigation target independent of `Location` vs `LocationLink` wire form.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NavigationTarget {
    pub uri: String,
    pub target_range: LspRange,
    pub selection_range: LspRange,
    pub is_link: bool,
}

/// Context snippet extracted around a target line for peek previews.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetSnippet {
    pub target: NavigationTarget,
    pub first_line: u32,
    pub lines: Vec<String>,
    pub highlight_line: u32,
}

/// Stateless helper engine for LSP navigation requests and responses.
#[derive(Debug, Clone, Default)]
pub struct NavigationEngine {
    default_include_declaration: bool,
    max_targets: usize,
}

impl NavigationEngine {
    /// Creates a navigation engine with a hard cap on returned targets.
    pub fn new(default_include_declaration: bool, max_targets: usize) -> Result<Self> {
        if max_targets == 0 {
            return Err(LspClientError::InvalidState(
                "navigation max_targets must be greater than zero".to_owned(),
            ));
        }
        debug!(target: "lsp_client", max_targets, "initialized NavigationEngine");
        Ok(Self {
            default_include_declaration,
            max_targets,
        })
    }

    /// Builds JSON-RPC params for the requested navigation method.
    #[must_use]
    pub fn build_params(
        &self,
        kind: NavigationKind,
        uri: &str,
        position: LspPosition,
        include_declaration: Option<bool>,
    ) -> Value {
        if kind == NavigationKind::References {
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": position.line, "character": position.character },
                "context": {
                    "includeDeclaration": include_declaration.unwrap_or(self.default_include_declaration)
                }
            })
        } else {
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": position.line, "character": position.character }
            })
        }
    }

    /// Parses `null`, a single `Location`, `Vec<Location>`, or `Vec<LocationLink>`,
    /// returning deduplicated targets sorted deterministically.
    pub fn parse_response(&self, result: &Value) -> Result<Vec<NavigationTarget>> {
        let mut raw = Vec::new();
        match result {
            Value::Null => return Ok(Vec::new()),
            Value::Object(_) => raw.push(parse_single_target(result)?),
            Value::Array(items) => {
                for item in items {
                    raw.push(parse_single_target(item)?);
                }
            }
            _ => {
                return Err(LspClientError::Protocol(
                    "expected null, object, or array for LSP navigation result".to_owned(),
                ));
            }
        }

        let mut deduped = BTreeSet::new();
        for target in raw {
            deduped.insert(target);
        }
        Ok(deduped.into_iter().take(self.max_targets).collect())
    }

    /// Extracts a peek preview snippet from in-memory UTF-8 document text.
    #[must_use]
    pub fn extract_snippet(
        &self,
        target: &NavigationTarget,
        source_text: &str,
        context_lines: u32,
    ) -> TargetSnippet {
        let all_lines: Vec<&str> = source_text.lines().collect();
        let focus = target.selection_range.start.line;
        let first = focus.saturating_sub(context_lines);
        let last_exclusive = focus
            .saturating_add(context_lines)
            .saturating_add(1)
            .min(all_lines.len() as u32);
        let mut lines = Vec::new();
        let start_idx = first as usize;
        let end_idx = last_exclusive as usize;
        if start_idx < end_idx && end_idx <= all_lines.len() {
            for line in &all_lines[start_idx..end_idx] {
                lines.push((*line).to_owned());
            }
        }
        TargetSnippet {
            target: target.clone(),
            first_line: first,
            lines,
            highlight_line: focus,
        }
    }
}

/// Converts an LSP UTF-16 code-unit column on `line_text` to a UTF-8 byte offset.
#[must_use]
pub fn utf16_col_to_byte_offset(line_text: &str, utf16_col: u32) -> usize {
    let mut seen_units = 0u32;
    for (byte_idx, ch) in line_text.char_indices() {
        if seen_units >= utf16_col {
            return byte_idx;
        }
        seen_units = seen_units.saturating_add(ch.len_utf16() as u32);
    }
    line_text.len()
}

/// Converts a UTF-8 byte offset on `line_text` back to an LSP UTF-16 column.
#[must_use]
pub fn byte_offset_to_utf16_col(line_text: &str, byte_offset: usize) -> u32 {
    let clamped = byte_offset.min(line_text.len());
    let mut units = 0u32;
    for (idx, ch) in line_text.char_indices() {
        if idx >= clamped {
            break;
        }
        units = units.saturating_add(ch.len_utf16() as u32);
    }
    units
}

fn parse_single_target(value: &Value) -> Result<NavigationTarget> {
    if let Some(target_uri) = value.get("targetUri").and_then(Value::as_str) {
        let target_range = parse_range(value.get("targetRange"))?;
        let selection_range = value
            .get("targetSelectionRange")
            .map(|_| parse_range(value.get("targetSelectionRange")))
            .transpose()?
            .unwrap_or(target_range);
        return Ok(NavigationTarget {
            uri: target_uri.to_owned(),
            target_range,
            selection_range,
            is_link: true,
        });
    }

    let uri = value
        .get("uri")
        .and_then(Value::as_str)
        .ok_or_else(|| LspClientError::Protocol("missing 'uri' or 'targetUri'".to_owned()))?;
    let range = parse_range(value.get("range"))?;
    Ok(NavigationTarget {
        uri: uri.to_owned(),
        target_range: range,
        selection_range: range,
        is_link: false,
    })
}

fn parse_range(value: Option<&Value>) -> Result<LspRange> {
    let obj = value.ok_or_else(|| LspClientError::Protocol("missing LSP range".to_owned()))?;
    Ok(LspRange {
        start: parse_position(obj.get("start"))?,
        end: parse_position(obj.get("end"))?,
    })
}

fn parse_position(value: Option<&Value>) -> Result<LspPosition> {
    let obj = value.ok_or_else(|| LspClientError::Protocol("missing LSP position".to_owned()))?;
    let line = obj
        .get("line")
        .and_then(Value::as_u64)
        .ok_or_else(|| LspClientError::Protocol("invalid LSP position.line".to_owned()))?;
    let character = obj
        .get("character")
        .and_then(Value::as_u64)
        .ok_or_else(|| LspClientError::Protocol("invalid LSP position.character".to_owned()))?;
    Ok(LspPosition {
        line: u32::try_from(line)
            .map_err(|_| LspClientError::Protocol("line exceeds u32".to_owned()))?,
        character: u32::try_from(character)
            .map_err(|_| LspClientError::Protocol("character exceeds u32".to_owned()))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_deduplicates_location_links() -> Result<()> {
        let engine = NavigationEngine::new(true, 50)?;
        let payload = json!([
            {
                "targetUri": "file:///b.rs",
                "targetRange": { "start": { "line": 10, "character": 0 }, "end": { "line": 12, "character": 1 } },
                "targetSelectionRange": { "start": { "line": 10, "character": 3 }, "end": { "line": 10, "character": 9 } }
            },
            {
                "targetUri": "file:///a.rs",
                "targetRange": { "start": { "line": 2, "character": 0 }, "end": { "line": 4, "character": 1 } },
                "targetSelectionRange": { "start": { "line": 2, "character": 3 }, "end": { "line": 2, "character": 8 } }
            },
            {
                "targetUri": "file:///a.rs",
                "targetRange": { "start": { "line": 2, "character": 0 }, "end": { "line": 4, "character": 1 } },
                "targetSelectionRange": { "start": { "line": 2, "character": 3 }, "end": { "line": 2, "character": 8 } }
            }
        ]);
        let targets = engine.parse_response(&payload)?;
        assert_eq!(targets.len(), 2);
        assert_eq!(targets[0].uri, "file:///a.rs");
        assert!(targets[0].is_link);
        Ok(())
    }

    #[test]
    fn utf16_conversion_handles_surrogate_pair_emoji() {
        let line = "a😀b";
        // 'a' = 1 unit (byte 0), '😀' = 2 units (byte 1..5), 'b' = 1 unit (byte 5)
        assert_eq!(utf16_col_to_byte_offset(line, 3), 5);
        assert_eq!(byte_offset_to_utf16_col(line, 5), 3);
    }

    #[test]
    fn build_params_includes_declaration_for_references() -> Result<()> {
        let engine = NavigationEngine::new(false, 10)?;
        let params = engine.build_params(
            NavigationKind::References,
            "file:///lib.rs",
            LspPosition {
                line: 4,
                character: 7,
            },
            Some(true),
        );
        assert_eq!(params["context"]["includeDeclaration"], json!(true));
        Ok(())
    }
}
