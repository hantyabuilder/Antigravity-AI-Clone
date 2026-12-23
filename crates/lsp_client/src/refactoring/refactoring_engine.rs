//! Module `lsp_client::refactoring::refactoring_engine`.
//!
//! Domain responsibility: LSP 3.17 refactoring requests (`rename`,
//! `prepareRename`, `codeAction`), `WorkspaceEdit` normalization (`changes` and
//! `documentChanges`), overlap detection, and reverse-order UTF-16-safe edit
//! application.

use crate::error::{LspClientError, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tracing::debug;

/// Zero-based line/UTF-16 character coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RefactorPosition {
    pub line: u32,
    pub character: u32,
}

/// Half-open LSP edit range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RefactorRange {
    pub start: RefactorPosition,
    pub end: RefactorPosition,
}

/// Single replacement edit targeting a document URI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefactorTextEdit {
    pub range: RefactorRange,
    pub new_text: String,
}

/// File-level operation embedded inside `WorkspaceEdit.documentChanges`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceOp {
    CreateFile { uri: String },
    RenameFile { old_uri: String, new_uri: String },
    DeleteFile { uri: String },
}

/// Normalized representation of an LSP `WorkspaceEdit`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NormalizedWorkspaceEdit {
    pub text_edits: BTreeMap<String, Vec<RefactorTextEdit>>,
    pub resource_ops: Vec<ResourceOp>,
}

/// Pure-Rust LSP refactoring codec and safe text-edit applicator.
#[derive(Debug, Clone, Default)]
pub struct RefactoringEngine {
    max_edits_per_file: usize,
}

impl RefactoringEngine {
    /// Creates a refactoring engine enforcing per-file edit count limits.
    pub fn new(max_edits_per_file: usize) -> Result<Self> {
        if max_edits_per_file == 0 {
            return Err(LspClientError::InvalidState(
                "refactoring max_edits_per_file must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "lsp_client",
            max_edits_per_file,
            "initialized RefactoringEngine"
        );
        Ok(Self { max_edits_per_file })
    }

    /// Builds JSON-RPC params for `textDocument/rename`.
    #[must_use]
    pub fn build_rename_params(
        &self,
        uri: &str,
        position: RefactorPosition,
        new_name: &str,
    ) -> Value {
        json!({
            "textDocument": { "uri": uri },
            "position": { "line": position.line, "character": position.character },
            "newName": new_name
        })
    }

    /// Builds JSON-RPC params for `textDocument/codeAction`.
    #[must_use]
    pub fn build_code_action_params(
        &self,
        uri: &str,
        range: RefactorRange,
        only_kinds: &[&str],
    ) -> Value {
        let mut context = json!({ "diagnostics": [] });
        if !only_kinds.is_empty() {
            context["only"] = json!(only_kinds);
        }
        json!({
            "textDocument": { "uri": uri },
            "range": {
                "start": { "line": range.start.line, "character": range.start.character },
                "end": { "line": range.end.line, "character": range.end.character }
            },
            "context": context
        })
    }

    /// Parses an LSP `WorkspaceEdit` JSON payload into normalized edits and resource ops.
    pub fn parse_workspace_edit(&self, value: &Value) -> Result<NormalizedWorkspaceEdit> {
        let mut normalized = NormalizedWorkspaceEdit::default();

        if let Some(changes) = value.get("changes").and_then(Value::as_object) {
            for (uri, edits_val) in changes {
                let list = parse_edit_array(edits_val)?;
                if list.len() > self.max_edits_per_file {
                    return Err(LspClientError::Protocol(format!(
                        "too many edits for '{uri}'"
                    )));
                }
                normalized.text_edits.entry(uri.clone()).or_default().extend(list);
            }
        }

        if let Some(doc_changes) = value.get("documentChanges").and_then(Value::as_array) {
            for entry in doc_changes {
                if let Some(kind) = entry.get("kind").and_then(Value::as_str) {
                    match kind {
                        "create" => {
                            let uri = req_str(entry, "uri")?;
                            normalized.resource_ops.push(ResourceOp::CreateFile { uri });
                        }
                        "rename" => {
                            let old_uri = req_str(entry, "oldUri")?;
                            let new_uri = req_str(entry, "newUri")?;
                            normalized
                                .resource_ops
                                .push(ResourceOp::RenameFile { old_uri, new_uri });
                        }
                        "delete" => {
                            let uri = req_str(entry, "uri")?;
                            normalized.resource_ops.push(ResourceOp::DeleteFile { uri });
                        }
                        other => {
                            return Err(LspClientError::Protocol(format!(
                                "unknown resource op kind '{other}'"
                            )));
                        }
                    }
                    continue;
                }
                let uri = entry
                    .get("textDocument")
                    .and_then(|td| td.get("uri"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        LspClientError::Protocol("missing textDocument.uri in edit".to_owned())
                    })?;
                let edits_val = entry
                    .get("edits")
                    .ok_or_else(|| LspClientError::Protocol("missing edits array".to_owned()))?;
                let list = parse_edit_array(edits_val)?;
                if list.len() > self.max_edits_per_file {
                    return Err(LspClientError::Protocol(format!(
                        "too many edits for '{uri}'"
                    )));
                }
                normalized
                    .text_edits
                    .entry(uri.to_owned())
                    .or_default()
                    .extend(list);
            }
        }

        Ok(normalized)
    }

    /// Validates non-overlap and applies `edits` onto `source` in reverse position order.
    pub fn apply_text_edits(&self, source: &str, edits: &[RefactorTextEdit]) -> Result<String> {
        if edits.is_empty() {
            return Ok(source.to_owned());
        }
        let mut sorted: Vec<RefactorTextEdit> = edits.to_vec();
        sorted.sort_by(|a, b| a.range.start.cmp(&b.range.start).then_with(|| a.range.end.cmp(&b.range.end)));

        for pair in sorted.windows(2) {
            if pair[0].range.end > pair[1].range.start {
                return Err(LspClientError::Protocol(
                    "overlapping text edits in WorkspaceEdit".to_owned(),
                ));
            }
        }

        let line_starts = compute_line_starts(source);
        let mut out = source.to_owned();
        for edit in sorted.iter().rev() {
            let start = pos_to_byte_offset(&out, &line_starts, edit.range.start)?;
            let end = pos_to_byte_offset(&out, &line_starts, edit.range.end)?;
            if start > end || end > out.len() {
                return Err(LspClientError::Protocol(
                    "edit byte range out of bounds".to_owned(),
                ));
            }
            out.replace_range(start..end, &edit.new_text);
        }
        Ok(out)
    }
}

fn compute_line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (idx, b) in text.bytes().enumerate() {
        if b == b'\n' {
            starts.push(idx + 1);
        }
    }
    starts
}

fn pos_to_byte_offset(text: &str, line_starts: &[usize], pos: RefactorPosition) -> Result<usize> {
    let line_idx = pos.line as usize;
    let start = *line_starts
        .get(line_idx)
        .ok_or_else(|| LspClientError::Protocol(format!("line {} out of bounds", pos.line)))?;
    let next_start = line_starts.get(line_idx + 1).copied().unwrap_or(text.len());
    let line_slice = &text[start..next_start.min(text.len())];
    let mut units = 0u32;
    for (rel_idx, ch) in line_slice.char_indices() {
        if units >= pos.character {
            return Ok(start + rel_idx);
        }
        if ch == '\n' || ch == '\r' {
            break;
        }
        units = units.saturating_add(ch.len_utf16() as u32);
    }
    Ok(start + line_slice.trim_end_matches(['\r', '\n']).len())
}

fn parse_edit_array(val: &Value) -> Result<Vec<RefactorTextEdit>> {
    let arr = val
        .as_array()
        .ok_or_else(|| LspClientError::Protocol("expected array of TextEdit".to_owned()))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let range = parse_range(item.get("range"))?;
        let new_text = req_str(item, "newText")?;
        out.push(RefactorTextEdit { range, new_text });
    }
    Ok(out)
}

fn parse_range(val: Option<&Value>) -> Result<RefactorRange> {
    let obj = val.ok_or_else(|| LspClientError::Protocol("missing edit range".to_owned()))?;
    Ok(RefactorRange {
        start: parse_pos(obj.get("start"))?,
        end: parse_pos(obj.get("end"))?,
    })
}

fn parse_pos(val: Option<&Value>) -> Result<RefactorPosition> {
    let obj = val.ok_or_else(|| LspClientError::Protocol("missing edit position".to_owned()))?;
    let line = obj
        .get("line")
        .and_then(Value::as_u64)
        .ok_or_else(|| LspClientError::Protocol("invalid edit line".to_owned()))?;
    let character = obj
        .get("character")
        .and_then(Value::as_u64)
        .ok_or_else(|| LspClientError::Protocol("invalid edit character".to_owned()))?;
    Ok(RefactorPosition {
        line: u32::try_from(line).map_err(|_| LspClientError::Protocol("line overflow".to_owned()))?,
        character: u32::try_from(character)
            .map_err(|_| LspClientError::Protocol("character overflow".to_owned()))?,
    })
}

fn req_str(obj: &Value, field: &str) -> Result<String> {
    obj.get(field)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| LspClientError::Protocol(format!("missing string field '{field}'")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_applies_multiple_non_overlapping_edits() -> Result<()> {
        let engine = RefactoringEngine::new(64)?;
        let payload = json!({
            "documentChanges": [
                { "kind": "rename", "oldUri": "file:///old.rs", "newUri": "file:///new.rs" },
                {
                    "textDocument": { "uri": "file:///new.rs", "version": 3 },
                    "edits": [
                        {
                            "range": { "start": { "line": 0, "character": 3 }, "end": { "line": 0, "character": 6 } },
                            "newText": "renamed"
                        },
                        {
                            "range": { "start": { "line": 1, "character": 4 }, "end": { "line": 1, "character": 7 } },
                            "newText": "renamed"
                        }
                    ]
                }
            ]
        });

        let edit = engine.parse_workspace_edit(&payload)?;
        assert_eq!(edit.resource_ops.len(), 1);
        let src = "fn foo() {}\n    foo();\n";
        let updated = engine.apply_text_edits(src, &edit.text_edits["file:///new.rs"])?;
        assert_eq!(updated, "fn renamed() {}\n    renamed();\n");
        Ok(())
    }

    #[test]
    fn rejects_overlapping_edits() -> Result<()> {
        let engine = RefactoringEngine::new(16)?;
        let edits = vec![
            RefactorTextEdit {
                range: RefactorRange {
                    start: RefactorPosition { line: 0, character: 0 },
                    end: RefactorPosition { line: 0, character: 5 },
                },
                new_text: "a".to_owned(),
            },
            RefactorTextEdit {
                range: RefactorRange {
                    start: RefactorPosition { line: 0, character: 3 },
                    end: RefactorPosition { line: 0, character: 6 },
                },
                new_text: "b".to_owned(),
            },
        ];
        assert!(engine.apply_text_edits("hello world", &edits).is_err());
        Ok(())
    }
}
