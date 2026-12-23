//! Module `codebase_intelligence::bm25::bm25_state`.
//!
//! Domain responsibility: lexical BM25 corpus statistics including document
//! count, total token length, vocabulary size, and index dirty flag.

use serde::{Deserialize, Serialize};

use crate::bm25::bm25_config::Bm25Config;
use crate::bm25::bm25_types::Bm25TokenizerProfile;
use crate::error::Result;

/// Live corpus state tracked alongside the inverted BM25 posting lists.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Bm25State {
    pub tokenizer_profile: Bm25TokenizerProfile,
    pub doc_count: usize,
    pub vocabulary_terms: usize,
    pub total_doc_tokens: u64,
    pub avg_doc_len: f64,
    pub needs_idf_refresh: bool,
}

impl Bm25State {
    /// Initializes an empty BM25 state snapshot validated against `config`.
    pub fn from_config(config: &Bm25Config) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            tokenizer_profile: config.tokenizer_profile,
            doc_count: 0,
            vocabulary_terms: 0,
            total_doc_tokens: 0,
            avg_doc_len: 0.0,
            needs_idf_refresh: false,
        })
    }

    /// Updates corpus length statistics when adding a document of `token_len` tokens.
    pub fn add_document(&mut self, token_len: usize, new_vocab_terms: usize) {
        self.doc_count = self.doc_count.saturating_add(1);
        self.total_doc_tokens = self.total_doc_tokens.saturating_add(token_len as u64);
        self.vocabulary_terms = self.vocabulary_terms.saturating_add(new_vocab_terms);
        self.avg_doc_len = (self.total_doc_tokens as f64) / (self.doc_count.max(1) as f64);
        self.needs_idf_refresh = true;
    }

    /// Marks IDF cache synchronized with current corpus document count.
    pub fn mark_idf_fresh(&mut self) {
        self.needs_idf_refresh = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_average_document_length_and_idf_dirty_flag() {
        let mut st = Bm25State::from_config(&Bm25Config::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.add_document(40, 12);
            state.add_document(60, 8);
            assert_eq!(state.doc_count, 2);
            assert!((state.avg_doc_len - 50.0).abs() < 0.001);
            assert!(state.needs_idf_refresh);
            state.mark_idf_fresh();
            assert!(!state.needs_idf_refresh);
        }
    }
}
