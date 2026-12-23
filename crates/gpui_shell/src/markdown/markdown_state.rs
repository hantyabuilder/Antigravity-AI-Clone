//! Module `gpui_shell::markdown::markdown_state`.
//!
//! Domain responsibility: incremental streaming markdown state for assistant
//! responses and artifacts, tracking open code fences, active link hover, and
//! collapsed/expanded block sets.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Incremental render state for a streaming or static Markdown document view.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MarkdownState {
    pub doc_id: String,
    pub total_bytes_ingested: usize,
    pub inside_fenced_code_block: bool,
    pub active_fence_lang: Option<String>,
    pub hovered_link: Option<String>,
    pub collapsed_block_indices: BTreeSet<usize>,
}

impl MarkdownState {
    /// Initializes render state for `doc_id`.
    #[must_use]
    pub fn new(doc_id: impl Into<String>) -> Self {
        Self {
            doc_id: doc_id.into(),
            ..Self::default()
        }
    }

    /// Scans an appended streaming chunk to maintain balanced code-fence state.
    pub fn ingest_chunk(&mut self, chunk: &str) {
        self.total_bytes_ingested = self.total_bytes_ingested.saturating_add(chunk.len());
        for line in chunk.lines() {
            let trimmed = line.trim_start();
            if let Some(after_ticks) = trimmed.strip_prefix("```") {
                if self.inside_fenced_code_block {
                    self.inside_fenced_code_block = false;
                    self.active_fence_lang = None;
                } else {
                    self.inside_fenced_code_block = true;
                    let lang = after_ticks.trim();
                    self.active_fence_lang = if lang.is_empty() {
                        None
                    } else {
                        Some(lang.to_owned())
                    };
                }
            }
        }
    }

    /// Toggles collapsed state for a collapsible block (code fence, long diff, table).
    pub fn toggle_block_collapsed(&mut self, block_index: usize) -> bool {
        if self.collapsed_block_indices.contains(&block_index) {
            self.collapsed_block_indices.remove(&block_index);
            false
        } else {
            self.collapsed_block_indices.insert(block_index);
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_fenced_code_block_balance_across_streaming_chunks() {
        let mut st = MarkdownState::new("msg-1");
        st.ingest_chunk("Here is code:\n```rust\nfn main() {}\n");
        assert!(st.inside_fenced_code_block);
        assert_eq!(st.active_fence_lang.as_deref(), Some("rust"));
        st.ingest_chunk("```\nDone.");
        assert!(!st.inside_fenced_code_block);
        assert_eq!(st.active_fence_lang, None);
    }
}
